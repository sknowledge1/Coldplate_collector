use std::cell::RefCell;
use std::net::TcpListener;

use coldplate_proto::checksum::seal_report;
use serde_json::json;

use super::*;
use crate::ask::Answers;
use crate::folder::{Publish, public};
use crate::record::{self, Recording, Step};
use server::{BASE, FORK, Pretend, TOKEN, UP, stand_for_github, stand_in};

pub(crate) mod server;

thread_local! {
    static PACKAGES: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub(crate) fn packages() -> Option<PathBuf> {
    PACKAGES.with_borrow(Clone::clone)
}

pub(crate) fn save_in(name: &str) -> PathBuf {
    let folder = folder(name);
    PACKAGES.set(Some(folder.clone()));
    folder
}

pub(crate) fn package() -> Package {
    Package {
        title: "Devices: OCTO 1020 & flow meter".into(),
        body: "Made up.\n\n- `fixtures/octo-1020-2`".into(),
        branch: "collector/octo-1020+highflow-1017".into(),
        files: vec![
            (
                "fixtures/octo-1020-2/device.json".into(),
                b"{\"format\": 2, \"unit\": 2}\n".to_vec(),
            ),
            (
                "fixtures/octo-1020-2/feature-03.bin".into(),
                vec![3, 0, 255, 0, 1],
            ),
            ("fixtures/octo-1020-2/string0.bin".into(), vec![4, 3, 9, 4]),
            (
                "fixtures/highflow-1017-2/string0.bin".into(),
                vec![4, 3, 9, 4],
            ),
            (
                "fixtures/highflow-1017-2/README.md".into(),
                "Größe 1 °C\n".into(),
            ),
            (
                "setups/octo-1020-2+highflow-1017-2.json".into(),
                setup(&["octo-1020-2", "highflow-1017-2"]),
            ),
        ],
        names: [("octo-1020-2".into(), "OCTO".into())].into(),
        changes: vec!["OCTO: a made-up number stands in.".into()],
        ..Package::default()
    }
}

fn setup(folders: &[&str]) -> Vec<u8> {
    let devices: Vec<_> = folders.iter().map(|f| json!({"folder": f})).collect();
    format!("{}\n", json!({"devices": devices})).into()
}

pub(crate) fn tested() -> Vec<Recording> {
    let mut copies = crate::demo::recordings();
    let mut settings = copies[1].files["feature-03.bin"].clone();
    settings[7] ^= 1;
    seal_report(&mut settings);
    let after = copies[1].stream[0].1.clone();
    copies[1].reactions.push(Step {
        test: "store",
        at: 0,
        write: record::Write::Feature(settings.clone()),
        answer: record::Answer::Ok,
        took: 9,
        read: Some(settings),
        status: vec![(310, after)],
    });
    copies
}

fn end(sending: &Sending) -> Stage {
    loop {
        match sending.wait().expect("the run goes on") {
            Stage::Check { .. } => sending.agree(),
            stage @ (Stage::Done { .. } | Stage::Failed(_)) => return stage,
            Stage::Code { .. } | Stage::Working(_) => {}
        }
    }
}

fn failed(sending: &Sending) -> Problem {
    match end(sending) {
        Stage::Failed(problem) => problem,
        other => panic!("{other:?}"),
    }
}

fn done(sending: &Sending) -> (String, bool) {
    match end(sending) {
        Stage::Done { address, earlier } => (address, earlier),
        other => panic!("{other:?}"),
    }
}

fn told(sending: &Sending) -> Vec<Doing> {
    let mut told = vec![];
    loop {
        match sending.wait().expect("the run goes on") {
            Stage::Check { .. } => sending.agree(),
            Stage::Working(doing) => told.push(doing),
            Stage::Done { .. } | Stage::Failed(_) => return told,
            Stage::Code { .. } => {}
        }
    }
}

fn counts(done: &[usize]) -> Vec<Doing> {
    let of = package().files.len();
    done.iter().map(|&done| Doing::Files { done, of }).collect()
}

fn folder(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("coldplate-collect-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder
}

fn no_answer() {
    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    stand_for_github(&address, &Arc::default());
}

pub(crate) fn saved(name: &str, package: &Package) -> Saved {
    Saved::save(&folder(name), package).unwrap()
}

#[test]
fn a_package_becomes_one_pull_request() {
    let github = Pretend::new();
    github.world().polls = [
        json!({"error": "authorization_pending"}),
        json!({"error": "slow_down", "interval": 10}),
    ]
    .into();
    github.world().fork_after = 3;
    let package = package();
    let sending = github.send(&package);

    let Some(Stage::Code { code, minutes }) = sending.wait() else {
        panic!("a code comes first");
    };
    assert_eq!((code.as_str(), minutes), ("WDJB-MJHT", 15));
    let check = sending.wait();
    let Some(Stage::Check {
        account,
        destination,
        files,
        ..
    }) = &check
    else {
        panic!("{check:?}");
    };
    assert_eq!(account, "helper");
    assert_eq!(
        destination,
        "https://github.com/sknowledge1/virtual_devices"
    );
    assert_eq!(files.len(), package.files.len());
    assert_eq!(files[1], "fixtures/octo-1020-2/feature-03.bin");
    thread::sleep(Duration::from_millis(100));
    assert!(github.world().written().is_empty());

    sending.agree();
    let mut told = vec![];
    let address = loop {
        match sending.wait() {
            Some(Stage::Working(doing)) => told.push(doing),
            Some(Stage::Done { address, earlier }) => {
                assert!(!earlier);
                break address;
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(
        address,
        "https://github.com/sknowledge1/virtual_devices/pull/20"
    );
    assert_eq!(told.first(), Some(&Doing::Copy));
    assert_eq!(told.last(), Some(&Doing::Request));
    assert_eq!(told[1..told.len() - 1], counts(&[0, 1, 3, 6]));
    assert!(sending.wait().is_none());

    let world = github.world();
    let polls: Vec<_> = world
        .seen
        .iter()
        .filter(|seen| seen.path.starts_with("/login/"))
        .map(|seen| seen.at.as_secs())
        .collect();
    assert_eq!(polls, [0, 5, 10, 20]);

    let written = world.written();
    let paths: Vec<_> = written.iter().map(|seen| seen.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            &format!("{UP}/forks"),
            &format!("{FORK}/git/blobs"),
            &format!("{FORK}/git/blobs"),
            &format!("{FORK}/git/trees"),
            &format!("{FORK}/git/commits"),
            &format!("{FORK}/git/refs"),
            &format!("{UP}/pulls"),
        ]
    );
    assert!(
        written
            .windows(2)
            .all(|pair| pair[1].at - pair[0].at >= Duration::from_secs(1))
    );
    assert!(
        world
            .seen
            .iter()
            .all(|seen| seen.signed || seen.path.starts_with("/login/"))
    );

    assert_eq!(world.trees.values().next().unwrap(), &package.files);
    let commit = world.commits.values().next().unwrap();
    let person = json!({
        "name": "helper", "email": "4242+helper@users.noreply.github.com",
    });
    assert_eq!(commit["author"], person);
    assert_eq!(commit["committer"], person);
    assert_eq!(commit["parents"], json!([BASE]));
    assert_eq!(commit["message"], package.title);
    let pull = &world.pulls[0];
    assert_eq!(pull["base"], "main");
    assert_eq!(pull["maintainer_can_modify"], true);
    assert_eq!(
        (&pull["title"], &pull["body"]),
        (&json!(package.title), &json!(package.body))
    );
    assert_eq!(
        pull["head"]["label"],
        format!("helper:{}", branch(&package))
    );
}

#[test]
fn the_sign_in_can_end_in_other_ways() {
    for (answer, wanted) in [
        (json!({"error": "access_denied"}), Problem::Declined),
        (json!({"error": "expired_token"}), Problem::Expired),
        (
            json!({"error": "unverified_user_email"}),
            Problem::Unverified,
        ),
        (json!({"error": "device_flow_disabled"}), Problem::Old),
    ] {
        let github = Pretend::new();
        github.world().polls = [answer].into();
        let sending = github.send(&package());
        assert_eq!(failed(&sending), wanted);
        assert_eq!(github.world().asked("/user"), 0);
        if wanted.again() {
            sending.again();
            assert!(!done(&sending).1);
        }
    }

    let github = Pretend::new();
    github.world().polls = (0..200)
        .map(|_| json!({"error": "authorization_pending"}))
        .collect();
    assert_eq!(failed(&github.send(&package())), Problem::Expired);

    let github = Pretend::new();
    github.world().scope = "";
    assert_eq!(failed(&github.send(&package())), Problem::Narrow);
}

#[test]
fn repeating_never_makes_a_second_pull_request() {
    for path in [
        "/git/blobs",
        "/git/trees",
        "/git/commits",
        "/git/refs",
        "/pulls",
        "/forks",
    ] {
        let github = Pretend::new();
        github.lose(path);
        let sending = github.send(&package());
        assert!(!done(&sending).1, "{path}");
        let world = github.world();
        assert_eq!((world.pulls.len(), world.branches.len()), (1, 1), "{path}");
    }

    let github = Pretend::new();
    github.fail("/pulls", 502, "", json!({}));
    let first = github.send(&package());
    assert_eq!(failed(&first), Problem::Down);
    drop(first);
    assert!(github.world().pulls.is_empty());
    let (address, earlier) = done(&github.send(&package()));
    assert!(!earlier);
    assert_eq!(github.world().asked(&format!("{FORK}/git/trees")), 1);

    let again = github.send(&package());
    assert!(matches!(again.wait(), Some(Stage::Code { .. })));
    assert_eq!(
        again.wait(),
        Some(Stage::Done {
            address,
            earlier: true
        })
    );
    assert_eq!(github.world().pulls.len(), 1);
}

#[test]
fn the_projects_owner_needs_no_copy() {
    let github = Pretend::new();
    github.world().login = "sknowledge1";
    github.world().branches.insert("main".into(), BASE.into());
    let told = told(&github.send(&package()));
    assert!(!told.contains(&Doing::Copy), "{told:?}");
    assert_eq!(told.last(), Some(&Doing::Request));
    let world = github.world();
    assert_eq!(world.asked(&format!("{UP}/forks")), 0);
    assert_eq!((world.pulls.len(), world.branches.len()), (1, 2));
}

#[test]
fn the_count_is_full_only_when_the_text_files_are_there() {
    let github = Pretend::new();
    github.fail("/git/trees", 422, "", json!({"message": "Made up"}));
    let told = told(&github.send(&package()));
    assert_eq!(told[1..], counts(&[0, 1, 3]));
}

#[test]
fn nothing_in_the_project_is_replaced() {
    let github = Pretend::new();
    github.world().paths.push("fixtures/octo-1021");
    github.world().paths.push("fixtures/octo-1021/pages.jsonl");
    github.world().paths.push("setups");
    github.world().paths.push("setups/octo-1020.json");
    let taken = taken(&stand_in()).unwrap();

    let check = |path: &str| {
        taken.check(&Package {
            files: vec![(path.into(), vec![])],
            ..package()
        })
    };
    for path in [
        "fixtures/octo-1020/reactions.jsonl",
        "fixtures/octo-1020/pages.jsonl",
        "fixtures/octo-1020-2/device.json",
        "setups/octo-1020-2.json",
    ] {
        assert_eq!(check(path), Ok(()));
    }
    for path in [
        "fixtures/octo-1020/device.json",
        "fixtures/octo-1020/status.jsonl",
        "fixtures/octo-1021/pages.jsonl",
        "setups/octo-1020.json",
    ] {
        assert_eq!(check(path), Err(Problem::Taken(path.into())));
    }
    let clash = Package {
        files: vec![("fixtures/octo-1021/pages.jsonl".into(), vec![])],
        ..package()
    };
    let problem = failed(&github.send(&clash));
    assert_eq!(
        problem,
        Problem::Taken("fixtures/octo-1021/pages.jsonl".into())
    );
    assert!(github.world().written().is_empty());
}

#[test]
fn a_busy_github_is_given_time() {
    let github = Pretend::new();
    let busy = json!({"message": "You have exceeded a secondary rate limit."});
    github.fail("/git/blobs", 403, "Retry-After: 30\r\n", busy.clone());
    github.fail("/git/trees", 403, "", busy);
    let sending = github.send(&package());
    let mut breaks = vec![];
    loop {
        match sending.wait().unwrap() {
            Stage::Check { .. } => sending.agree(),
            Stage::Working(Doing::Break(seconds)) => breaks.push(seconds),
            Stage::Done { .. } => break,
            Stage::Failed(problem) => panic!("{problem:?}"),
            _ => {}
        }
    }
    assert_eq!(breaks, [30, 60]);
    let world = github.world();
    for (path, least) in [("/git/blobs", 30), ("/git/trees", 60)] {
        let at: Vec<_> = world
            .seen
            .iter()
            .filter(|seen| seen.path.ends_with(path))
            .map(|seen| seen.at)
            .collect();
        assert!(at[1] - at[0] >= Duration::from_secs(least));
    }
    drop(world);

    let github = Pretend::new();
    let limit = json!({"message": "API rate limit exceeded for user ID 4242."});
    github.fail("/git/trees", 403, "Retry-After: 1800\r\n", limit);
    let sending = github.send(&package());
    assert_eq!(failed(&sending), Problem::Limited(30));
    sending.again();
    assert!(!done(&sending).1);
    assert_eq!(github.world().asked("/login/device/code"), 1);
}

#[test]
fn an_account_that_cannot_copy_is_told_what_to_do() {
    let github = Pretend::new();
    let answer = "Managed accounts cannot fork this repository.";
    github.fail("/forks", 403, "", json!({"message": answer}));
    let sending = github.send(&package());
    let problem = failed(&sending);
    assert_eq!(problem, Problem::Account(answer.into()));
    assert!(problem.text().contains("personal account"));
    sending.again();
    assert!(!done(&sending).1);
    assert_eq!(github.world().asked("/login/device/code"), 2);

    let github = Pretend::new();
    github.fail("/git/blobs", 401, "", json!({"message": "Bad credentials"}));
    assert_eq!(failed(&github.send(&package())), Problem::SignedOut);

    let github = Pretend::new();
    github.world().fork_after = usize::MAX;
    assert_eq!(failed(&github.send(&package())), Problem::Slow);
}

#[test]
fn without_a_network_nothing_is_lost() {
    no_answer();
    let sending = Sending::start(&package(), None, false);
    assert_eq!(failed(&sending), Problem::Offline);
    assert!(existing(false).recv().is_err());

    let packages = folder("offline");
    let saved = Saved::save(&packages, &package()).unwrap();
    let fork = Fork::of("helper", &saved).unwrap();
    assert_eq!(fork.sent(&saved.package, false), Err(Problem::Offline));
    fs::remove_dir_all(packages).unwrap();
}

#[test]
fn a_browser_upload_is_not_sent_again() {
    let github = Pretend::new();
    let packages = folder("both");
    let saved = Saved::save(&packages, &package()).unwrap();
    let fork = Fork::of("helper", &saved).unwrap();
    assert_eq!(fork.sent(&saved.package, false), Ok(None));

    github.uploaded(&package(), 9);
    let found = Saved::waiting(&packages).remove(0);
    let sending = Sending::start(&found.package, Some(&found.folder), false);
    let (address, earlier) = done(&sending);
    assert!(earlier && address.ends_with("/pull/9"));
    assert!(github.world().written().is_empty());
    assert!(Saved::waiting(&packages).is_empty());
    fs::remove_dir_all(packages).unwrap();
}

#[test]
fn cancelling_stops_before_anything_is_created() {
    let github = Pretend::new();
    let mut kit = stand_in();
    kit.time = Box::new(Clock::default());
    let sending = Sending::with(kit, &package(), None);
    assert!(matches!(sending.wait(), Some(Stage::Code { .. })));
    sending.cancel();
    assert_eq!(sending.wait(), None);
    assert_eq!(github.world().asked("/login/oauth/access_token"), 0);

    let sending = github.send(&package());
    sending.wait();
    assert!(matches!(sending.wait(), Some(Stage::Check { .. })));
    sending.cancel();
    sending.agree();
    assert_eq!(sending.wait(), None);
    assert!(github.world().written().is_empty());
}

#[test]
fn saved_packages_wait_until_they_are_sent() {
    let packages = folder("saved");
    assert!(Saved::waiting(&packages).is_empty());
    let first = Saved::save(&packages, &package()).unwrap();
    let mut other = package();
    other.files[0].1.push(b' ');
    assert_ne!(branch(&package()), branch(&other));
    Saved::save(&packages, &other).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&first.folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    let waiting = Saved::waiting(&packages);
    assert_eq!(waiting.len(), 2);
    let found = waiting
        .iter()
        .find(|saved| saved.folder == first.folder)
        .unwrap();
    assert_eq!(found.package.files, package().files);
    assert_eq!(found.package.title, package().title);
    assert_eq!(found.package.names, package().names);
    let file = first
        .folder
        .join(UPLOAD)
        .join("fixtures/octo-1020-2/feature-03.bin");
    assert_eq!(fs::read(file).unwrap(), [3, 0, 255, 0, 1]);

    Pretend::new();
    let sending = Sending::start(&found.package, Some(&found.folder), false);
    let (address, _) = done(&sending);
    let waiting = Saved::waiting(&packages);
    assert_eq!(waiting.len(), 1);
    assert_ne!(waiting[0].folder, first.folder);
    let again = Saved::save(&packages, &package()).unwrap();
    assert_eq!(again.sent, Some(address));
    let kept: String = fs::read_to_string(first.folder.join(NOTE)).unwrap();
    assert!(!kept.contains(TOKEN));
    fs::remove_dir_all(packages).unwrap();
}

#[test]
fn a_saved_package_holds_none_of_the_replaced_names() {
    let copies = crate::demo::recordings();
    let package = public(&copies, &Answers::default(), &Publish::checked(&[])).unwrap();
    assert!(package.changes.concat().contains("Radiator left"));
    let packages = folder("names");
    let mut folders = vec![Saved::save(&packages, &package).unwrap().folder];
    let mut files = 0;
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            files += 1;
            let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
            for name in ["Radiator", "Front fan", "Top fan", "Rear fan"] {
                assert!(!text.contains(name), "{} holds {name}", path.display());
            }
        }
    }
    assert_eq!(files, package.files.len() + 1);
    fs::remove_dir_all(packages).unwrap();
}

#[test]
fn a_changed_copy_replaces_the_one_before_unless_that_was_uploaded() {
    let packages = folder("changed");
    let mut other = package();
    other.files[0].1.push(b' ');
    let first = Saved::save(&packages, &package()).unwrap();
    let second = Saved::save(&packages, &other).unwrap();
    first.give_way_to(&second);
    assert_eq!(Saved::waiting(&packages).len(), 1);

    Pretend::new();
    Fork::of("helper", &second).unwrap();
    let first = Saved::save(&packages, &package()).unwrap();
    second.give_way_to(&first);
    assert_eq!(Saved::waiting(&packages).len(), 2);
    fs::remove_dir_all(packages).unwrap();
}

#[test]
fn the_files_can_be_uploaded_in_the_browser() {
    let github = Pretend::new();
    let package = package();
    let [mail, copy] = by_hand();
    assert_eq!(mail.address, "https://github.com/settings/emails");
    assert_eq!(
        copy.address,
        "https://github.com/sknowledge1/virtual_devices/fork"
    );

    let packages = folder("by-hand");
    let saved = Saved::save(&packages, &package).unwrap();
    let fork = Fork::of(" https://github.com/Helper/ ", &saved).unwrap();
    let [upload, request] = fork.pages(&package);
    assert_eq!(
        upload.address,
        "https://github.com/Helper/virtual_devices/upload/main"
    );
    assert!(upload.text.contains("fixtures, setups"));
    assert_eq!(
        request.address,
        "https://github.com/sknowledge1/virtual_devices/compare/main...Helper:main\
         ?quick_pull=1&title=Devices:%20OCTO%201020%20%26%20flow%20meter\
         &body=Made%20up.%0A%0A-%20%60fixtures/octo-1020-2%60"
    );
    assert_eq!(fork.sent(&package, false), Ok(None));
    let mut other = package.clone();
    other.files.truncate(1);
    github.uploaded(&other, 8);
    assert_eq!(fork.sent(&package, false), Ok(None));
    github.world().pulls.clear();
    github.uploaded(&package, 9);
    let sent = fork.sent(&package, false).unwrap().unwrap();
    assert!(sent.ends_with("/pull/9"));
    assert!(
        github
            .world()
            .seen
            .iter()
            .all(|seen| !seen.signed && seen.method == "GET")
    );

    let no_name = "This can’t be a GitHub user name. Check it, then try again.";
    for name in ["", "a b", "../x?"] {
        assert_eq!(Fork::of(name, &saved).err(), Some(no_name.into()));
    }
    let whole = Fork::of("https://github.com/Helper/virtual_devices/", &saved);
    assert_eq!(whole.unwrap().head(), "Helper:main");
    fs::remove_dir_all(packages).unwrap();
}

#[test]
fn no_upload_page_opens_for_a_file_the_project_has() {
    let github = Pretend::new();
    let package = package();
    let free = |package: &Package| may_upload(package, false).recv().unwrap();
    assert_eq!(free(&package), Ok(()));
    github.world().paths.push("fixtures/octo-1020-2");
    let first = package.files[0].0.clone();
    assert_eq!(free(&package), Err(Problem::Taken(first)));

    no_answer();
    assert_eq!(free(&package), Err(Problem::Offline));

    let many = Package {
        files: (0..101)
            .map(|n| (format!("fixtures/a/{n}"), vec![]))
            .collect(),
        ..package
    };
    assert_eq!(free(&many), Err(Problem::TooMany(101)));
}

#[test]
fn the_demo_shows_the_whole_way() {
    let sending = Sending::start(&package(), None, true);
    assert_eq!(done(&sending).0, "https://example.com/pull/1");
    let known = existing(true).recv().unwrap();
    assert!(known.contains(&"fixtures/octo-1021/device.json".into()));
    let packages = folder("demo");
    let saved = Saved::save(&packages, &package()).unwrap();
    let fork = Fork::of("demo-account", &saved).unwrap();
    assert!(fork.sent(&saved.package, true).unwrap().is_some());
    fs::remove_dir_all(packages).unwrap();
}
