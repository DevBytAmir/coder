//! `coder run --prompt-file`, through the real binary. `podman` is a stand-in script on
//! `PATH` that records the tool container's arguments and what it reads on stdin.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

const FAKE_PODMAN: &str = r#"#!/bin/sh
case "$1 $2" in
  "network exists") exit 0 ;;
  "network inspect") echo true; exit 0 ;;
esac
case "$*" in
  *"proxy-admin-revoke-self"*) exit 0 ;;
  *"proxy-admin GET /admin/status"*) echo '{"active_sessions":0}'; exit 0 ;;
  *"proxy-admin POST /admin/tokens"*) echo '{"token":"fake-token"}'; exit 0 ;;
  "run "*"--label=coder.run=1"*)
    printf '%s\n' "$@" > "$FAKE/tool-args"
    cat > "$FAKE/tool-stdin"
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

fn setup() -> (tempfile::TempDir, tempfile::TempDir, tempfile::TempDir) {
    let home = tempfile::tempdir().unwrap();
    // not the system temp dir: the guard refuses it on macOS
    let project = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let fake = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(fake.path().join("bin")).unwrap();
    let podman = fake.path().join("bin/podman");
    std::fs::write(&podman, FAKE_PODMAN).unwrap();
    std::fs::set_permissions(&podman, std::fs::Permissions::from_mode(0o755)).unwrap();
    let config = home.path().join(".config/coder");
    std::fs::create_dir_all(&config).unwrap();
    let secrets = config.join("secrets.env");
    std::fs::write(&secrets, "").unwrap();
    std::fs::set_permissions(&secrets, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(coder(home.path(), fake.path())
        .args(["config", "check"])
        .output()
        .unwrap()
        .status
        .success());
    (home, project, fake)
}

fn run_with_prompt(tool: &str, project: &Path, home: &Path, fake: &Path) -> Vec<String> {
    let task = project.join("task.md");
    std::fs::write(&task, "fix the bug\n").unwrap();
    let out = coder(home, fake)
        .args(["run", tool, "--provider", "ollama", "--yes", "-C"])
        .arg(project)
        .arg("--prompt-file")
        .arg(&task)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::read_to_string(fake.join("tool-args"))
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn a_prompt_file_reaches_the_tool_on_stdin() {
    let (home, project, fake) = setup();
    let args = run_with_prompt("pi", project.path(), home.path(), fake.path());
    let tool = args.iter().position(|a| a == "pi").unwrap();
    assert_eq!(args[tool + 1], "-p");
    assert!(!args.iter().any(|a| a.contains("fix the bug")), "{args:?}");
    assert_eq!(
        std::fs::read_to_string(fake.path().join("tool-stdin")).unwrap(),
        "fix the bug\n"
    );
}

#[test]
fn a_prompt_file_is_mounted_read_only_for_aider() {
    let (home, project, fake) = setup();
    let args = run_with_prompt("aider", project.path(), home.path(), fake.path());
    let mount = args
        .iter()
        .find(|a| a.ends_with(":/run/coder/prompt.md:ro"))
        .expect("the prompt is not mounted");
    let tool = args.iter().position(|a| a == "aider").unwrap();
    assert_eq!(args[tool + 1], "--message-file");
    assert_eq!(args[tool + 2], "/run/coder/prompt.md");
    // the stored copy is private to the run and gone once it has ended
    let host = mount.trim_end_matches(":/run/coder/prompt.md:ro");
    assert!(!Path::new(host).exists(), "{host} was left behind");
}
