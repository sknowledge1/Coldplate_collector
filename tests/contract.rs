use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const WINDOW: &[&[&str]] = &[
    &["--language", "en", "--design", "dark"],
    &["--language", "de", "--design", "light"],
    &["--language", "de", "--design", "dark", "--demo"],
    &[
        "--language",
        "en",
        "--design",
        "light",
        "--wanted",
        "VISION, Display",
    ],
    &[
        "--language",
        "de",
        "--design",
        "dark",
        "--demo",
        "--wanted",
        "VISION, Display",
    ],
];

const PASSED: &[(&str, &[&[&str]])] = &[
    ("0.8.0", WINDOW),
    ("0.9.0", WINDOW),
    ("0.10.0", WINDOW),
    ("0.11.0", WINDOW),
    ("0.11.1", WINDOW),
];

const PROMISED: &[&[&str]] = &[
    &["--language", "an unknown code"],
    &["--design", "light"],
    &["--design", "dark"],
    &["--demo"],
    &["--wanted", "VISION, Display"],
    &["--cli"],
    &["--cli", "--demo", "--seconds", "600"],
    &["--cli", "--seconds", "1", "--backup", "backup.xml"],
];

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if home.exists() {
            fs::remove_dir_all(&home).unwrap();
        }
        fs::create_dir_all(&home).unwrap();
        Self(home)
    }

    fn collector(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_coldplate-collect"));
        #[cfg(unix)]
        command.env_clear();
        command
            .env("HOME", &self.0)
            .env("XDG_STATE_HOME", self.0.join("state"))
            .env("XDG_CONFIG_HOME", self.0.join("config"))
            .env("LANG", "C");
        command
    }

    fn status(&self) -> String {
        said(&self.collector().arg("--status").output().unwrap())
    }
}

fn said(output: &Output) -> String {
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn line(unfinished: bool) -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!("{{\"version\":\"{version}\",\"unfinished\":{unfinished}}}\n")
}

#[test]
fn what_each_coldplate_passes_is_still_accepted() {
    let home = Home::new("passed");
    let passed = PASSED
        .iter()
        .flat_map(|(version, calls)| calls.iter().map(move |call| (*version, *call)));
    for (version, call) in passed.chain(PROMISED.iter().map(|call| ("the contract", *call))) {
        let output = home.collector().args(call).arg("--status").output();
        let output = output.unwrap();
        assert!(
            output.status.success(),
            "{version}: {call:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn an_option_nobody_promised_is_refused() {
    let home = Home::new("refused");
    for call in [&["--unheard-of"][..], &["--design", "pink"]] {
        let output = home.collector().args(call).arg("--status").output();
        assert!(!output.unwrap().status.success(), "{call:?}");
    }
}

#[test]
fn a_demo_report_goes_to_a_pipe() {
    let home = Home::new("report");
    let call = [
        "--cli",
        "--demo",
        "--seconds",
        "1",
        "--wanted",
        "VISION, Display",
    ];
    let report = said(&home.collector().args(call).output().unwrap());
    assert!(report.starts_with("**Coldplate device report**, example only"));
    assert!(report.contains("**Page wanted:** VISION, Display"));
    assert!(report.contains(&format!("\"collector\": \"{}\"", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn a_fresh_computer_has_nothing_unfinished() {
    let home = Home::new("fresh");
    assert_eq!(home.status(), line(false));
    assert!(!home.0.join("state").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn a_way_back_on_disk_is_unfinished() {
    let home = Home::new("way-back");
    let folder = home.0.join("state/coldplate-collect");
    fs::create_dir_all(folder.join("packages")).unwrap();
    fs::write(folder.join("f011-1000000001-1.baseline.done"), "{}").unwrap();
    assert_eq!(home.status(), line(false));
    fs::write(folder.join("f011-1000000001.json"), "{}").unwrap();
    assert_eq!(home.status(), line(true));
}

#[cfg(target_os = "linux")]
#[test]
fn an_installed_login_start_is_unfinished() {
    let home = Home::new("login-start");
    let unit = home
        .0
        .join("config/systemd/user/default.target.wants/coldplate-collect-restore.service");
    fs::create_dir_all(unit.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("../coldplate-collect-restore.service", &unit).unwrap();
    assert_eq!(home.status(), line(true));
    fs::remove_file(&unit).unwrap();
    assert_eq!(home.status(), line(false));
    let entry = home
        .0
        .join("config/autostart/coldplate-collect-restore.desktop");
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    fs::write(&entry, "").unwrap();
    assert_eq!(home.status(), line(true));
}

#[cfg(target_os = "linux")]
#[test]
fn the_restore_variable_restores_whatever_the_options() {
    let home = Home::new("restore");
    let entry = home
        .0
        .join("config/autostart/coldplate-collect-restore.desktop");
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    for call in [
        &["--language", "de", "--design", "dark"][..],
        &["--unheard-of"],
        &[],
    ] {
        fs::write(&entry, "").unwrap();
        let mut restore = home.collector();
        restore.env("COLDPLATE_COLLECT_RESTORE", "1").args(call);
        assert_eq!(said(&restore.output().unwrap()), "");
        assert!(!entry.exists(), "{call:?}");
    }
    fs::write(&entry, "").unwrap();
    let mut asked = home.collector();
    asked.env("COLDPLATE_COLLECT_RESTORE", "1").arg("--status");
    assert_eq!(said(&asked.output().unwrap()), line(true));
    assert!(entry.exists());
}
