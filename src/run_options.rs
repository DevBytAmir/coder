//! `coder run --prompt-file`: give the tool its task from a file.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::config::tools::ToolConfig;
use crate::orchestrate::guard::resolve_lexical;

/// Where a tool that reads its prompt from a file finds it in the container.
pub const CONTAINER_PROMPT: &str = "/run/coder/prompt.md";

/// The largest prompt file accepted.
pub const MAX_PROMPT_BYTES: u64 = 1 << 20;

/// How a tool is given `--prompt-file`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// On the tool's stdin.
    Stdin,
    /// As a read-only file at [`CONTAINER_PROMPT`].
    File,
}

/// The tool's one-shot arguments and how the prompt reaches it; they grant no permission.
/// # Errors
/// Returns an error for a tool coder doesn't know how to give a prompt to.
pub fn prompt_delivery(tool: &ToolConfig) -> Result<(Vec<String>, Delivery)> {
    let (args, delivery): (&[&str], Delivery) = match tool.binary.as_str() {
        "claude" | "pi" => (&["-p"], Delivery::Stdin),
        "opencode" => (&["run"], Delivery::Stdin),
        "aider" => (&["--message-file", CONTAINER_PROMPT], Delivery::File),
        other => bail!(
            "--prompt-file works with claude, opencode, pi and aider, not `{other}`; pass the \
             prompt after `--` instead"
        ),
    };
    Ok((args.iter().map(|a| (*a).to_string()).collect(), delivery))
}

/// The prompt in `path`, refused if it is in `protected` (coder's own files), links followed.
/// # Errors
/// Returns an error if the file can't be read, is empty or too large, or is protected.
pub fn read_prompt(path: &Path, protected: &[PathBuf]) -> Result<String> {
    let context = || format!("--prompt-file {}", path.display());
    let real = std::fs::canonicalize(path).with_context(context)?;
    let resolved = resolve_lexical(&real);
    if protected
        .iter()
        .any(|dir| resolved.starts_with(resolve_lexical(dir)))
    {
        bail!("{}: coder's own files are never sent to a model", context());
    }
    if !std::fs::metadata(&real).with_context(context)?.is_file() {
        bail!("{}: not a regular file", context());
    }
    let mut text = String::new();
    std::fs::File::open(&real)
        .with_context(context)?
        .take(MAX_PROMPT_BYTES + 1)
        .read_to_string(&mut text)
        .with_context(context)?;
    if text.len() as u64 > MAX_PROMPT_BYTES {
        bail!("{}: larger than {MAX_PROMPT_BYTES} bytes", context());
    }
    if text.trim().is_empty() {
        bail!("{}: the file is empty", context());
    }
    Ok(text)
}

/// A prompt read from `--prompt-file`, held in a private copy for the length of the run,
/// so the caller may delete or change its file as soon as the run has started.
pub struct Prompt {
    leading_args: Vec<String>,
    delivery: Delivery,
    copy: tempfile::NamedTempFile,
}

impl Prompt {
    /// Read the prompt in `path` for `tool`.
    /// # Errors
    /// Returns an error if the prompt can't be read, or its private copy can't be made.
    pub fn load(path: &Path, tool: &ToolConfig, protected: &[PathBuf]) -> Result<Self> {
        let (leading_args, delivery) = prompt_delivery(tool)?;
        let text = read_prompt(path, protected)?;
        // created with mode 0600, in the user's temp folder, and removed on drop
        let mut copy = tempfile::Builder::new()
            .prefix("coder-prompt-")
            .suffix(".md")
            .tempfile()
            .context("storing the prompt")?;
        copy.write_all(text.as_bytes())
            .and_then(|()| copy.flush())
            .context("storing the prompt")?;
        Ok(Self {
            leading_args,
            delivery,
            copy,
        })
    }

    /// The prompt as the container's stdin, when the tool reads it there.
    /// # Errors
    /// Returns an error if the private copy can't be opened.
    pub fn stdin(&self) -> Result<Option<std::fs::File>> {
        (self.delivery == Delivery::Stdin)
            .then(|| std::fs::File::open(self.copy.path()))
            .transpose()
            .context("opening the stored prompt")
    }

    /// Whether the prompt takes the tool's stdin, so no terminal can be attached to it.
    #[must_use]
    pub fn takes_stdin(&self) -> bool {
        self.delivery == Delivery::Stdin
    }

    /// Add the prompt's mount and the tool's one-shot arguments to a `podman run` command.
    /// With `dry_run`, the mounted file is shown as `<prompt-file>`.
    pub fn apply(&self, args: &mut Vec<String>, tool: &ToolConfig, dry_run: bool) {
        let host = if dry_run {
            "<prompt-file>".to_string()
        } else {
            self.copy.path().display().to_string()
        };
        let volumes = if self.delivery == Delivery::File {
            vec![format!("{host}:{CONTAINER_PROMPT}:ro")]
        } else {
            Vec::new()
        };
        extend_tool_args(args, tool, &volumes, &self.leading_args);
    }
}

/// Add volumes and the tool's own leading arguments to a `podman run` command made by
/// [`crate::orchestrate::podman::run_tool_args`]: volumes go before the image, and the
/// arguments right after the tool's binary.
pub fn extend_tool_args(
    args: &mut Vec<String>,
    tool: &ToolConfig,
    volumes: &[String],
    leading: &[String],
) {
    let Some(image) = args
        .windows(2)
        .rposition(|w| w[0] == tool.image && w[1] == tool.binary)
    else {
        return;
    };
    args.splice(image + 2..image + 2, leading.iter().cloned());
    let flags: Vec<String> = volumes
        .iter()
        .flat_map(|v| ["-v".to_string(), v.clone()])
        .collect();
    args.splice(image..image, flags);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tools::ProjectRoot;
    use std::collections::HashMap;

    fn tool(binary: &str) -> ToolConfig {
        ToolConfig {
            image: "coder-sandbox".to_string(),
            binary: binary.to_string(),
            project_root: ProjectRoot::Cwd,
            data_volume: None,
            extra_env: HashMap::new(),
            wire_format: None,
            model_args: None,
            memory: None,
            cpus: None,
        }
    }

    #[test]
    fn each_known_tool_gets_its_one_shot_mode_and_no_permissions() {
        assert_eq!(
            prompt_delivery(&tool("claude")).unwrap(),
            (vec!["-p".to_string()], Delivery::Stdin)
        );
        assert_eq!(
            prompt_delivery(&tool("opencode")).unwrap(),
            (vec!["run".to_string()], Delivery::Stdin)
        );
        assert_eq!(
            prompt_delivery(&tool("pi")).unwrap(),
            (vec!["-p".to_string()], Delivery::Stdin)
        );
        let (args, delivery) = prompt_delivery(&tool("aider")).unwrap();
        assert_eq!(args, ["--message-file", CONTAINER_PROMPT]);
        assert_eq!(delivery, Delivery::File);
        assert!(prompt_delivery(&tool("vim")).is_err());
    }

    #[test]
    fn prompt_files_are_read_but_coders_own_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        std::fs::create_dir(&config).unwrap();
        std::fs::write(config.join("secrets.env"), "K=v").unwrap();
        let protected = [config.clone()];
        let task = dir.path().join("task.md");
        std::fs::write(&task, "do it\n").unwrap();
        assert_eq!(read_prompt(&task, &protected).unwrap(), "do it\n");

        assert!(read_prompt(&config.join("secrets.env"), &protected).is_err());
        #[cfg(unix)]
        {
            let link = dir.path().join("innocent.md");
            std::os::unix::fs::symlink(config.join("secrets.env"), &link).unwrap();
            assert!(read_prompt(&link, &protected).is_err());
        }
        std::fs::write(&task, "  \n").unwrap();
        assert!(read_prompt(&task, &protected).is_err());
        std::fs::write(&task, "x".repeat((1 << 20) + 1)).unwrap();
        assert!(read_prompt(&task, &protected).is_err());
        assert!(read_prompt(dir.path(), &protected).is_err());
    }

    #[test]
    fn the_prompt_goes_on_stdin_or_into_a_read_only_mount() {
        let dir = tempfile::tempdir().unwrap();
        let task = dir.path().join("task.md");
        std::fs::write(&task, "do it\n").unwrap();
        let podman = |binary: &str| -> Vec<String> {
            ["run", "-i", "coder-sandbox", binary, "--model", "m"]
                .map(String::from)
                .to_vec()
        };

        let claude = tool("claude");
        let prompt = Prompt::load(&task, &claude, &[]).unwrap();
        assert!(prompt.takes_stdin());
        assert!(prompt.stdin().unwrap().is_some());
        let mut args = podman("claude");
        prompt.apply(&mut args, &claude, false);
        assert_eq!(
            args,
            ["run", "-i", "coder-sandbox", "claude", "-p", "--model", "m"]
        );

        let aider = tool("aider");
        let prompt = Prompt::load(&task, &aider, &[]).unwrap();
        assert!(!prompt.takes_stdin());
        assert!(prompt.stdin().unwrap().is_none());
        let mut args = podman("aider");
        prompt.apply(&mut args, &aider, true);
        assert_eq!(
            args,
            [
                "run",
                "-i",
                "-v",
                "<prompt-file>:/run/coder/prompt.md:ro",
                "coder-sandbox",
                "aider",
                "--message-file",
                "/run/coder/prompt.md",
                "--model",
                "m"
            ]
        );
    }

    #[test]
    fn the_stored_prompt_outlives_its_file_and_goes_when_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let task = dir.path().join("task.md");
        std::fs::write(&task, "do it\n").unwrap();
        let prompt = Prompt::load(&task, &tool("claude"), &[]).unwrap();
        let stored = prompt.copy.path().to_path_buf();
        std::fs::remove_file(&task).unwrap();
        let mut text = String::new();
        prompt
            .stdin()
            .unwrap()
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "do it\n");
        drop(prompt);
        assert!(!stored.exists());
    }
}
