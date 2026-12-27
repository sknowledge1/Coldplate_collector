use std::process::Command;

#[test]
fn wrong_options_are_refused_with_2() {
    for call in [
        &["--cli", "--demo", "--seconds", "0"][..],
        &["--cli", "--demo", "--seconds", "601"],
        &["--cli", "--demo", "--backup", "backup.xml"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_coldplate-collect"))
            .args(call)
            .env("HOME", env!("CARGO_TARGET_TMPDIR"))
            .env("XDG_STATE_HOME", env!("CARGO_TARGET_TMPDIR"))
            .env("XDG_CONFIG_HOME", env!("CARGO_TARGET_TMPDIR"))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{call:?}");
        assert!(output.stdout.is_empty(), "{call:?}");
    }
}
