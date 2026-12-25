//! A signal that arrives while `coder run` is still making the tool's container must not
//! leave the container, or a valid session token, behind. `podman` is a stand-in script on
//! `PATH`, so no container, network or key is involved.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// Making the tool's container takes two seconds; it exists only once they're over.
const FAKE_PODMAN: &str = r#"#!/bin/sh
case "$1 $2" in
  "network exists") exit 0 ;;
  "network inspect") echo true; exit 0 ;;
esac
case "$*" in
  *"proxy-admin-revoke-self"*)
    echo revoked >> "$FAKE/revoked"; exit 0 ;;
  *"proxy-admin GET /admin/status"*)
    echo '{"active_sessions":0}'; exit 0 ;;
  *"proxy-admin POST /admin/tokens"*)
    echo '{"token":"fake-token"}'; exit 0 ;;
  "run "*"--label=coder.run=1"*)
    : > "$FAKE/creating"; sleep 2
    previous=""
    for arg in "$@"; do
      [ "$previous" = "--name" ] && : > "$FAKE/containers/$arg"
      previous="$arg"
    done
    exit 0 ;;
esac
exit 0
"#;

fn coder(home: &Path, fake: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_coder"));
    let path = std::env::var("PATH").unwrap_or_default();
    cmd.env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .env("PATH", format!("{}:{path}", fake.join("bin").display()))
        .env("FAKE", fake);
    cmd
}

#[test]
fn a_signal_while_the_container_is_being_made_leaves_none() {
    let home = tempfile::tempdir().unwrap();
    // not the system temp dir: the guard refuses it on macOS
    let project = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let fake = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(fake.path().join("bin")).unwrap();
    std::fs::create_dir_all(fake.path().join("containers")).unwrap();
    let podman = fake.path().join("bin/podman");
    std::fs::write(&podman, FAKE_PODMAN).unwrap();
    std::fs::set_permissions(&podman, std::fs::Permissions::from_mode(0o755)).unwrap();
    let config = home.path().join(".config/coder");
    std::fs::create_dir_all(&config).unwrap();
    let secrets = config.join("secrets.env");
    std::fs::write(&secrets, "").unwrap();
    std::fs::set_permissions(&secrets, std::fs::Permissions::from_mode(0o600)).unwrap();
    // write the default config once
    assert!(coder(home.path(), fake.path())
        .args(["config", "check"])
        .output()
        .unwrap()
        .status
        .success());

    let mut child = coder(home.path(), fake.path())
        .args(["run", "aider", "--provider", "ollama", "--yes", "-C"])
        .arg(project.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(fake.path().join("stderr")).unwrap())
        .spawn()
        .unwrap();
    for _ in 0..1200 {
        if fake.path().join("creating").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        fake.path().join("creating").exists(),
        "the container was never started: {}",
        std::fs::read_to_string(fake.path().join("stderr")).unwrap_or_default()
    );

    assert!(Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap()
        .success());
    child.wait().unwrap();

    std::thread::sleep(std::time::Duration::from_secs(3));
    let made = std::fs::read_dir(fake.path().join("containers")).unwrap();
    assert_eq!(made.count(), 0, "the container was made after the signal");
    assert!(
        fake.path().join("revoked").exists(),
        "the session token was not revoked"
    );
}
