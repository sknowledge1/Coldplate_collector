use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use aws_lc_rs::digest::{Context, SHA256};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use ureq::tls::{RootCerts, TlsConfig};

const KEY: &str = include_str!("../packaging/release-key.pub");
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LATEST: &str = "https://api.github.com/repos/sknowledge1/Coldplate_collector/releases/latest";
const STARTING: &str = "COLDPLATE_COLLECT_UPDATE";
const MAX_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
}

fn stable(tag: &str) -> Option<Version> {
    let version = Version::parse(tag.strip_prefix('v')?).ok()?;
    (version.pre.is_empty() && version.build.is_empty()).then_some(version)
}

fn newer(tag: &str) -> Option<Version> {
    let version = stable(tag)?;
    (version > Version::parse(CURRENT).ok()?).then_some(version)
}

fn program(version: &Version) -> String {
    if cfg!(windows) {
        format!("coldplate-collect-{version}.exe")
    } else {
        format!("Coldplate-Collect-{version}-x86_64.AppImage")
    }
}

fn names(version: &Version) -> [String; 3] {
    let sums = format!("Coldplate-Collect-{version}-SHA256SUMS");
    [program(version), format!("{sums}.minisig"), sums]
}

fn available(bytes: &[u8]) -> Option<Version> {
    let release: Release = serde_json::from_slice(bytes).ok()?;
    if release.draft || release.prerelease {
        return None;
    }
    let version = newer(&release.tag_name)?;
    names(&version)
        .iter()
        .all(|name| release.assets.iter().any(|asset| asset.name == *name))
        .then_some(version)
}

fn github(seconds: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .user_agent("coldplate-collect")
        .timeout_global(Some(Duration::from_secs(seconds)))
        .timeout_connect(Some(Duration::from_secs(10)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

pub(crate) fn check() -> Option<Version> {
    let mut response = github(15).get(LATEST).call().ok()?;
    available(
        &response
            .body_mut()
            .with_config()
            .limit(1024 * 1024)
            .read_to_vec()
            .ok()?,
    )
}

fn signed(key: &str, version: &Version, sums: &[u8], signature: &[u8]) -> Option<String> {
    let signature = Signature::decode(std::str::from_utf8(signature).ok()?).ok()?;
    PublicKey::decode(key)
        .ok()?
        .verify(sums, &signature, false)
        .ok()?;
    if signature.trusted_comment() != format!("Coldplate Collector {version}") {
        return None;
    }
    let name = program(version);
    std::str::from_utf8(sums).ok()?.lines().find_map(|line| {
        let (hash, file) = line.split_once("  ")?;
        (file == name).then(|| hash.to_owned())
    })
}

fn hash(mut input: impl Read) -> io::Result<String> {
    let mut digest = Context::new(&SHA256);
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            return Ok(digest
                .finish()
                .as_ref()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect());
        }
        digest.update(&buffer[..count]);
    }
}

#[derive(Clone)]
pub(crate) struct Updates(PathBuf);

impl Updates {
    pub(crate) fn own(demo: bool) -> Option<Self> {
        if demo || !cfg!(target_arch = "x86_64") {
            return None;
        }
        #[cfg(target_os = "linux")]
        if coldplate_ipc::package::Kind::own() != Some(coldplate_ipc::package::Kind::AppImage)
            || crate::claim::left_unfinished()
        {
            return None;
        }
        Some(Self(crate::folder::state()?.join("updates")))
    }

    pub(crate) fn open_newer(&self) -> bool {
        if std::env::var_os(STARTING).is_some() {
            return false;
        }
        self.open_saved(KEY, launch)
    }

    fn copies(&self) -> impl Iterator<Item = (Version, PathBuf)> {
        fs::read_dir(&self.0)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                if !entry.file_type().ok()?.is_dir() {
                    return None;
                }
                let name = entry.file_name();
                let (tag, _) = name.to_str()?.split_once('_')?;
                Some((stable(tag)?, entry.path()))
            })
    }

    fn open_saved(&self, key: &str, open: impl Fn(&Path, &Version) -> bool) -> bool {
        let current = Version::parse(CURRENT).unwrap();
        let mut copies: Vec<_> = self.copies().filter(|(v, _)| *v > current).collect();
        copies.sort_unstable();
        copies.into_iter().rev().any(|(version, path)| {
            verified(key, &version, &path).is_some_and(|file| open(&file, &version))
        })
    }

    fn after_open(self) {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(1));
            self.remove_older(KEY, &Version::parse(CURRENT).unwrap(), unfinished);
        });
    }

    fn remove_older(&self, key: &str, running: &Version, unfinished: impl Fn() -> bool) {
        for (version, folder) in self.copies() {
            if version >= *running || verified(key, &version, &folder).is_none() {
                continue;
            }
            if unfinished() {
                return;
            }
            if remove_program(&folder, &version) {
                let [_, sig, sums] = names(&version);
                let _ = fs::remove_file(folder.join(sig));
                let _ = fs::remove_file(folder.join(sums));
                let _ = fs::remove_dir(folder);
            }
        }
    }

    pub(crate) fn install(&self, version: &Version) -> Result<(), Failure> {
        let github = github(300);
        self.save(
            version,
            KEY,
            |name| {
                let url = format!(
                    "{}/releases/download/v{version}/{name}",
                    env!("CARGO_PKG_REPOSITORY")
                );
                github
                    .get(url)
                    .call()
                    .map(|response| response.into_body())
                    .map_err(|_| Failure::Network)
            },
            launch,
        )
    }

    fn save(
        &self,
        version: &Version,
        key: &str,
        fetch: impl Fn(&str) -> Result<ureq::Body, Failure>,
        open: impl FnOnce(&Path, &Version) -> bool,
    ) -> Result<(), Failure> {
        let small = |name: &str| {
            fetch(name)?
                .into_with_config()
                .limit(16384)
                .read_to_vec()
                .map_err(|_| Failure::Network)
        };
        let [name, sig, sums] = names(version);
        let list = small(&sums)?;
        let signature = small(&sig)?;
        let expected = signed(key, version, &list, &signature).ok_or(Failure::Invalid)?;
        crate::folder::create(&self.0)?;
        let folder = tempfile::Builder::new()
            .prefix(&format!("v{version}_"))
            .tempdir_in(&self.0)?;
        let file = folder.path().join(&name);
        let mut output = File::create_new(&file)?;
        let mut reader = fetch(&name)?.into_with_config().limit(MAX_BYTES).reader();
        let mut buffer = vec![0; 64 * 1024];
        loop {
            let count = reader.read(&mut buffer).map_err(|_| Failure::Network)?;
            if count == 0 {
                break;
            }
            output.write_all(&buffer[..count])?;
        }
        output.sync_all()?;
        drop(output);
        if hash(File::open(&file)?)? != expected {
            return Err(Failure::Invalid);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&file, fs::Permissions::from_mode(0o700))?;
        }
        fs::write(folder.path().join(sums), list)?;
        let proof = folder.path().join(sig);
        fs::write(&proof, signature)?;
        let _ = folder.keep();
        if !open(&file, version) {
            let _ = fs::remove_file(proof);
            return Err(Failure::Start);
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Network,
    Invalid,
    Save,
    Start,
}

impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Save
    }
}

fn verified(key: &str, version: &Version, folder: &Path) -> Option<PathBuf> {
    let [name, sig, sums] = names(version);
    let signature = fs::read(folder.join(sig)).ok()?;
    let list = fs::read(folder.join(sums)).ok()?;
    let expected = signed(key, version, &list, &signature)?;
    let path = folder.join(name);
    (hash(File::open(&path).ok()?).ok()? == expected).then_some(path)
}

fn unfinished() -> bool {
    #[cfg(target_os = "linux")]
    {
        crate::claim::left_unfinished()
    }
    #[cfg(windows)]
    {
        false
    }
}

#[cfg(target_os = "linux")]
fn remove_program(folder: &Path, version: &Version) -> bool {
    coldplate_ipc::collector::Shelf::at(folder.to_owned())
        .remove(version)
        .unwrap_or(false)
}

#[cfg(windows)]
fn remove_program(folder: &Path, version: &Version) -> bool {
    fs::remove_file(folder.join(program(version))).is_ok()
}

fn launch(file: &Path, version: &Version) -> bool {
    #[cfg(target_os = "linux")]
    let Ok(_held) = File::open(file).and_then(|file| {
        file.lock_shared()?;
        Ok(file)
    }) else {
        return false;
    };
    if unfinished() {
        return false;
    }
    let mut command = Command::new(file);
    #[cfg(target_os = "linux")]
    coldplate_ipc::package::outside(&mut command);
    let Ok(mut child) = command
        .args(std::env::args_os().skip(1))
        .env(STARTING, version.to_string())
        .stdout(Stdio::piped())
        .spawn()
    else {
        return false;
    };
    let mut pipe = child.stdout.take().expect("piped stdout");
    let (tell, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut ready = [0; 6];
        let _ = tell.send(pipe.read_exact(&mut ready).is_ok() && &ready == b"ready\n");
    });
    let opened = wait.recv_timeout(Duration::from_secs(30)).unwrap_or(false);
    if !opened {
        let _ = child.try_wait();
    }
    opened
}

pub(crate) fn opened(updates: Option<Updates>) {
    if std::env::var(STARTING).as_deref() == Ok(CURRENT)
        && io::stdout().lock().write_all(b"ready\n").is_ok()
        && let Some(updates) = updates
    {
        updates.after_open();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DEMO_KEY: &str = "untrusted comment: test key
RWR062+6AmqG4ebx7T02WorrOS1u0b3TL63vt5t19gjitnJl20bGNAiF";
    const SUMS: &str = "45e28328f570b0d06bfb9cbc98e6d0fecde296f68f6c1053c41eec6571a357e1  Coldplate-Collect-10.0.0-x86_64.AppImage
45e28328f570b0d06bfb9cbc98e6d0fecde296f68f6c1053c41eec6571a357e1  coldplate-collect-10.0.0.exe
";
    const SIGNATURE: &str = "untrusted comment: test signature
RUR062+6AmqG4Wt5EkWhlJTonjZHCtSSu+Pgwa+MqhekCqAm2btWQRpXvOUksrOQcGWH+shTgWn03vP1JKJiQoyifGXOaIXgzAU=
trusted comment: Coldplate Collector 10.0.0
NsasZr8F8OQYYHPIqr7HU3NWqRPcECvE74vsQLlrOeNvPhZs1q/F84WYQU9dfe8xE4+IZaJokp2LzybjMRivDw==";

    fn release() -> Version {
        Version::new(10, 0, 0)
    }

    #[test]
    fn only_a_complete_newer_release_gets_a_button() {
        let assets = names(&release()).map(|name| json!({"name": name}));
        let mut latest =
            json!({"tag_name":"v10.0.0","draft":false,"prerelease":false,"assets":assets});
        assert_eq!(available(latest.to_string().as_bytes()), Some(release()));
        for flag in ["draft", "prerelease"] {
            latest[flag] = true.into();
            assert!(available(latest.to_string().as_bytes()).is_none());
            latest[flag] = false.into();
        }
        latest["assets"].as_array_mut().unwrap().remove(1);
        assert!(available(latest.to_string().as_bytes()).is_none());
        assert!(available(b"offline").is_none());
        assert!(newer(&format!("v{CURRENT}")).is_none());
        assert!(newer("v0.0.1").is_none());
        assert!(newer("v10.0.0-rc.1").is_none());
        assert!(newer("v10.0.0+other").is_none());
    }

    fn fetch(name: &str) -> Result<ureq::Body, Failure> {
        let [file, sig, sums] = names(&release());
        let data = if name == file {
            "demo collector"
        } else if name == sig {
            SIGNATURE
        } else if name == sums {
            SUMS
        } else {
            return Err(Failure::Network);
        };
        Ok(ureq::Body::builder().data(data))
    }

    #[test]
    fn one_click_opens_the_verified_program_and_the_shortcut_checks_it_again() {
        let dir = tempfile::tempdir().unwrap();
        let updates = Updates(dir.path().join("updates"));
        let mut opened = None;
        updates
            .save(&release(), DEMO_KEY, fetch, |file, version| {
                assert_eq!(*version, release());
                assert_eq!(fs::read(file).unwrap(), b"demo collector");
                opened = Some(file.to_owned());
                true
            })
            .unwrap();
        let file = opened.unwrap();
        assert!(updates.open_saved(DEMO_KEY, |copy, v| copy == file && *v == release()));
        fs::write(&file, b"broken").unwrap();
        assert!(!updates.open_saved(DEMO_KEY, |_, _| panic!("damaged copy")));
    }

    #[test]
    fn cleanup_keeps_current_and_recovery_copies_and_unrelated_files() {
        let dir = tempfile::tempdir().unwrap();
        let updates = Updates(dir.path().join("updates"));
        let mut original = PathBuf::new();
        for _ in 0..2 {
            updates
                .save(&release(), DEMO_KEY, fetch, |file, _| {
                    original = file.to_owned();
                    true
                })
                .unwrap();
        }
        let extra = original.with_file_name("notes");
        fs::write(&extra, b"keep").unwrap();
        let next = Version::new(11, 0, 0);
        updates.remove_older(DEMO_KEY, &release(), || false);
        updates.remove_older(DEMO_KEY, &next, || true);
        updates.remove_older(KEY, &next, || false);
        assert_eq!(updates.copies().count(), 2);
        let mut options = File::options();
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(1);
        }
        let held = options.read(true).open(&original).unwrap();
        held.lock_shared().unwrap();
        updates.remove_older(DEMO_KEY, &next, || false);
        assert!(original.exists());
        assert_eq!(updates.copies().count(), 1);
        drop(held);
        updates.remove_older(DEMO_KEY, &next, || false);
        assert!(!original.exists());
        assert_eq!(fs::read(extra).unwrap(), b"keep");
    }

    #[test]
    fn a_failed_update_leaves_the_original_alone() {
        let dir = tempfile::tempdir().unwrap();
        let updates = Updates(dir.path().join("updates"));
        let mut original = PathBuf::new();
        updates
            .save(&release(), DEMO_KEY, fetch, |file, _| {
                original = file.to_owned();
                true
            })
            .unwrap();
        let never = |_: &Path, _: &Version| panic!("unverified program");
        assert_eq!(
            updates.save(&release(), DEMO_KEY, |_| Err(Failure::Network), never),
            Err(Failure::Network)
        );
        assert_eq!(
            updates.save(&release(), KEY, fetch, never),
            Err(Failure::Invalid)
        );
        assert!(
            signed(
                DEMO_KEY,
                &Version::new(11, 0, 0),
                SUMS.as_bytes(),
                SIGNATURE.as_bytes()
            )
            .is_none()
        );
        let partial = |name: &str| {
            if name == program(&release()) {
                Ok(ureq::Body::builder().data("demo"))
            } else {
                fetch(name)
            }
        };
        assert_eq!(
            updates.save(&release(), DEMO_KEY, partial, never),
            Err(Failure::Invalid)
        );
        assert_eq!(
            updates.save(&release(), DEMO_KEY, fetch, |_, _| false),
            Err(Failure::Start)
        );
        assert!(updates.open_saved(DEMO_KEY, |file, _| {
            assert_eq!(file, original);
            true
        }));
    }
}
