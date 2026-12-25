# Changelog

All notable changes to this project are documented here. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.7.1] - 2026-12-25

### Added

- Pi has a model picker like opencode's. `coder models refresh` also writes
  `~/.config/coder/pi-models.json`, `coder build` bakes it into the image, and
  `coder-entrypoint` adds those models to Pi's `models.json` next to `default`.

### Changed

- Pi no longer pins the run's model when you give no `--model`, so its picker
  can choose, as opencode's does. `--model` still pins it.

## [0.7.0] - 2026-12-25

### Added

- Pi (`pi`) in the sandbox and in the default `tools.toml`. A new
  `coder-entrypoint` writes Pi's provider config from the proxy
  environment at start and fails early with a clear error if it is missing.
  Other tools pass through it unchanged.
- `coder run --prompt-file <file>` (alias `--task-file`) gives claude, pi,
  opencode, or aider its task from a file in its one-shot mode, so a long
  task doesn't travel through argv. See `docs/automation.md`.
- `claude-remote` in the default `tools.toml`: Claude Code with a short
  system prompt, ten skills, and no context-window cap, for open models behind
  an Anthropic-format endpoint.
- `pytest` in the sandbox. Python no longer leaves `__pycache__` files in the
  project, and Claude Code skips its onboarding and trust prompts.
- More tools in the sandbox: `python3` (with `venv`), `fd`, `jq`, `make`,
  `patch`, `ps`, `less`, `file`, `tree`, `zip`, `unzip`, and `xz`.
- Language servers for TypeScript and Python in the sandbox, and opencode
  set to use them, so the agent sees type errors after each edit.
- A note at `/etc/coder/AGENTS.md` in the sandbox telling each agent it has
  no internet access and what it can use. opencode, Claude Code, and aider
  all read it. See "What's in the sandbox" in `docs/usage.md`.

### Changed

- Release notes on GitHub are now the version's section of this
  changelog.
- The README is shorter: install and a quick start come first, and the
  details moved to `docs/usage.md`, `docs/automation.md`, and
  `docs/architecture.md`.

### Fixed

- The plugin's hook now also catches commands whose words are split by
  shell quoting, such as `c'o'der init` or `podman exec coder-pro'xy'`.
- The agent hook let a shell command reach the secrets file through a
  readable path, such as `~/.config/coder/models/../secrets.env`.
- Ctrl-C or SIGTERM while `coder run` was still making the tool's container
  left that container running afterwards, with its session token revoked.
  The interrupt handler now starts before the token is minted, and ends the
  container even while podman is still creating it.
- opencode's file search (glob and grep) failed in the sandbox: it tried
  to download ripgrep, and the sandbox has no internet access. The sandbox
  image now includes ripgrep. Run `coder build` to get it.
- aider, opencode, and Claude Code tried update checks, analytics, and
  downloads at startup that always fail in the sandbox, which slowed
  them down and filled their output with network errors. The sandbox
  image now turns those off.
- The default NIM model was retired by NVIDIA, so `coder run --provider
  nim` failed without `--model`. New configs use
  `nvidia/nemotron-3.5-lightning-30b-a3b`; in an existing
  `providers.toml`, change `default_model` under `[providers.nim]`.

### Security

- Updated `serde_json` to 1.0.157 for RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650, and `pin-project-lite` off a yanked release.

## [0.6.0] - 2026-11-24

### Added

- `coder build` works outside a coder checkout without flags: it
  downloads this version's source into
  `~/.local/share/coder/source/<version>` the first time and reuses it
  afterwards.
- `coder doctor` shows where coder keeps its files: the config
  directory, the generated model list, and the source `coder build`
  uses. These replace the `containers/sandbox` and `containers/proxy`
  checks, so `coder doctor --json` reports `config directory`, `model
  list`, and `build source` instead.
- Release binaries and `SHA256SUMS.txt` come with a signed build
  provenance attestation; check one with `gh attestation verify <file>
  --repo DevBytAmir/coder`.
- `Cargo.toml` declares the minimum Rust version, 1.91, and CI checks
  that coder still builds with it. It also lists the license, description
  and repository.

### Changed

- `coder models refresh` writes the generated opencode config to
  `~/.config/coder/opencode.jsonc` instead of
  `containers/sandbox/opencode.jsonc` in the current directory, so it
  works outside a checkout. `coder build` bakes that file into the
  sandbox image, and a plain `coder build` no longer resets opencode's
  model picker to the shipped default.
- `coder build --fetch` downloads into that same directory, replacing
  the copy there, instead of a temporary directory deleted after the
  build.

### Removed

- `coder build --keep`. The downloaded source is now always kept, in
  `~/.local/share/coder/source/<version>`.

### Fixed

- `url` is updated to 2.5.9 for RUSTSEC-2026-0592, a stack overflow in
  `Url::origin()` that coder doesn't call.
- `coder --help` no longer lists the internal `proxy-serve` command.
- Native Windows: `coder run` and `coder proxy up` work. Every path failed
  with "paths containing ':' are not supported for bind mounts", because
  Windows' canonical paths start with `\\?\`, which coder now removes.
- Native Windows: network and WSL paths (`\\server\share`, `\\wsl$\…`)
  are refused with a clear error instead of being passed to podman.
- The sandbox guard refuses Windows locations, natively (`C:\Windows`) and
  from WSL (`/mnt/c/Windows`), ignoring case: drive roots, `Windows`, the
  `Program Files` folders and `ProgramData` with everything in them, and
  `Users` and each user profile.
- `coder run --dry-run` refuses the directories a real run refuses, with
  exit code 77, instead of printing a podman command for them. A refused
  directory also exits 77 on Windows, where the bind-mount check used to
  fail first.
- opencode works without picking a model: the proxy replaces its
  `default` placeholder with the provider's `default_model`. It used to
  be sent upstream as is and fail with 404.
- `coder models refresh` keeps `coder/default` as opencode's default
  model instead of the first id alphabetically, which could be a model
  that can't chat.
- `coder hook pre-tool-use` denies `coder.exe init`, and on Windows
  catches secrets-file reads and `coder init` whatever the letter case
  (`gc ~\.CONFIG\Coder\secrets.env`).
- The plugin's hook command is plain `coder hook pre-tool-use`, so it
  also runs under cmd.exe.
- `coder doctor` finds `coder.exe` on `PATH` on Windows, instead of
  reporting "coder binary: not found on PATH" and exiting 1.
- The path to `~/.local/share/coder/source` uses one separator style on
  Windows.
- Shell completion scripts no longer offer the hidden internal commands
  (`proxy-serve`, `proxy-admin`, `proxy-admin-revoke-self`).
- In WSL, a secrets file on a Windows drive (`/mnt/c/…`) gets an error
  that explains `chmod` can't fix its permissions there, instead of
  suggesting `chmod 600`.
- `scripts/install.ps1`'s PATH hint adds the install folder to the User
  PATH only, instead of copying the whole session PATH into it.
- `SETUP.md` lists the packages a source build needs: a C toolchain,
  `pkg-config` and OpenSSL's headers.

## [0.5.0] - 2026-11-16

### Added

- `coder --version` / `-V`.
- `coder run --yes` / `-y`: sandbox the project directory without the
  confirmation prompt, for scripts and agents. Requires an explicit
  `-C`, and never overrides the refusal of `$HOME`, `/`, and other
  dangerous directories.
- A "Scripts and agents" section in the README, with the exit codes
  `coder` uses.
- Tool containers are labelled `coder.run`, so `podman ps --filter
  label=coder.run` lists active runs.
- `coder run --timeout <duration>` (`90`, `90s`, `30m`, `2h`): stop the
  tool container and exit with status 124 once the duration elapses.
  Podman's own `--timeout` is set 30 seconds later as a backstop, so
  the container is killed even if `coder` itself dies.
- Optional per-tool `memory` and `cpus` limits in `tools.toml`, passed
  to podman as `--memory`/`--cpus` and validated when the file loads.
- `coder doctor --json`: machine-readable results on stdout.
- `coder doctor` checks that each provider's upstream answers from the
  proxy's network, using a throwaway container and no credentials. An
  unreachable provider is a problem if it has a key loaded, and
  information otherwise.
- `coder hook pre-tool-use`: a `PreToolUse` hook for coding agents. It
  denies tool calls that would read the secrets file (file reads and
  edits, searches, shell commands, and `apply_patch` patches), run
  `coder init`, or print the proxy's environment (`podman exec`,
  `inspect`, or `cp` on `coder-proxy`, or reading `/proc/<pid>/environ`).
  Input it can't parse is let through.
- A `coder` plugin for Claude Code and Codex, with a marketplace for
  each (`.claude-plugin/` and `.agents/plugins/`). It adds the
  `run-in-sandbox` skill, which teaches the agent to hand tasks to
  `coder run`, and the hook above, which keeps provider keys out of the
  agent's context.
- `scripts/bump-version.sh`: sets the version in `Cargo.toml`,
  `Cargo.lock`, the plugin manifests, and the README badge. CI runs it
  with `--check` to catch versions that disagree.
- The `run-in-sandbox` skill covers installing `coder` when it's
  missing: with the install script rather than a source build, and with
  Podman and API keys left to the user.
- A GitHub bug-report form asking for the version, OS, podman version,
  and `coder doctor` output, with security reports pointed to private
  vulnerability reporting instead.
- `CONTRIBUTING.md`: the checks CI runs, the commit convention, and the
  release steps.

### Changed

- `coder run` without a terminal on stdin and without `--yes` now fails
  with exit code 64 instead of reading the prompt answer from stdin.
  Piping an answer in (`echo y | coder run ...`) no longer works; use
  `--yes -C <dir>`.
- A refused or declined sandbox-guard check now exits with status 77
  instead of 1.
- The sandbox-guard prompt is written to stderr, so it stays visible
  when stdout is piped.
- Tool containers are named `coder-run-<tool>-<id>` instead of getting
  a random podman name, so parallel runs can each be addressed.
- SIGINT during `coder run` now also stops the tool container, not
  just revokes its session token.
- When a signal kills the tool container's podman process, `coder run`
  exits with 128 + the signal number instead of 1.
- When podman is missing, `scripts/install.sh` prints the install
  command for the detected Linux distro, read from `/etc/os-release`,
  instead of a list for three distro families.

### Fixed

- Secrets-file entries with a blank value (e.g. `ANTHROPIC_API_KEY=` or
  `ANTHROPIC_API_KEY=""`) are now ignored instead of being loaded as an
  empty key, so `coder doctor` no longer reports an unset provider key
  as loaded.
- `scripts/install.sh` and `scripts/install.ps1` find the latest release
  through the GitHub web redirect instead of the API, which allows only
  60 anonymous requests an hour per IP.
- A missing secrets file is reported with its path.
- `coder models refresh` works for providers without a key (Ollama),
  and for upstreams at `host.containers.internal`, which only resolves
  inside containers.
- `coder models refresh` for Anthropic-format providers requests
  `/v1/models` with an `anthropic-version` header, instead of `/models`.
- `coder proxy up` while the proxy is running, and `coder proxy down`
  while it is stopped, now say so and succeed instead of failing with a
  podman error.
- Piping output into a command that exits early (`coder models list x |
  head`) no longer panics with "Broken pipe".
- SIGTERM and SIGHUP during `coder run` now revoke the session token and
  stop the tool container. Before, only SIGINT was handled, so a
  `coder run` killed by its caller left the container running and its
  token valid until the proxy's idle timeout.
- `SETUP.md` no longer lists installing Rust as a required step: the
  install script needs no Rust, and is now the recommended way. Rust is
  only needed to build from source. A note tells AI agents setting
  `coder` up to use the script and leave API keys to the user.

## [0.4.0] - 2026-11-02

### Added

- `README.md`, `SETUP.md`, and `SECURITY.md` covering architecture,
  threat model, and full install steps for Linux, macOS, native
  Windows, and Windows via WSL2.
- This changelog.

## [0.3.0] - 2026-11-02

### Added

- `coder build --fetch`: downloads the matching tagged source from
  GitHub and builds from it, for a standalone release binary with no
  local checkout. `--keep <dir>` persists and reuses it across builds
  instead of a one-off temp directory.
- `coder build --source-dir <path>`: build from an existing checkout
  at an arbitrary path instead of the current directory.
- `coder doctor` now checks that `containers/sandbox`/`containers/proxy`
  exist locally, and reports which configured providers have a key
  loaded from the secrets file.
- `scripts/install.sh`/`scripts/install.ps1`: detect OS/arch, download
  the matching release binary and its `SHA256SUMS.txt`, verify the
  checksum, install it, and check for `podman`.
- Release workflow now publishes `SHA256SUMS.txt` alongside every
  binary.

## [0.2.0] - 2026-11-02

### Added

- CI workflow: `cargo test` on Linux/macOS/Windows, `cargo fmt`/`cargo
  clippy --all-targets --all-features -- -D warnings -D clippy::all -D
  clippy::pedantic`, and `cargo audit`, all with dependency caching and
  `--locked`.
- Release workflow: builds and publishes `coder` binaries for
  linux-x86_64, linux-arm64, macos-x86_64, macos-arm64,
  windows-x86_64, and windows-arm64 on every `v*` tag.

## [0.1.0] - 2026-11-02

### Added

- `coder build`, `coder proxy up/down/status`, `coder run`, `coder
  models refresh/list`, `coder config check`, `coder doctor`, `coder
  init`, and `coder completions`.
- Credential-isolating proxy: tool containers never hold a real
  provider API key, reaching providers only through a session token
  scoped to a proxy container on an `--internal` podman network with
  no egress. The proxy alone holds real keys and real network access.
- Provider wire-format translation between OpenAI-style chat
  completions and Anthropic messages, so aider/opencode and Claude
  Code can share one proxy and one set of provider keys.
- Plaintext secrets-file provider key storage (`chmod 600` enforced on
  Unix), with the sandbox-guard confirmation prompt refusing to run
  against `$HOME`, `/`, and other dangerous directories.
- Container hardening on tool containers: `--cap-drop=ALL`,
  `--security-opt no-new-privileges`, `--pids-limit=256`.
- Verified live end to end against real NVIDIA NIM, OpenRouter, and
  Ollama providers.

[Unreleased]: https://github.com/DevBytAmir/coder/compare/v0.7.1...HEAD
[0.7.1]: https://github.com/DevBytAmir/coder/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/DevBytAmir/coder/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/DevBytAmir/coder/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/DevBytAmir/coder/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/DevBytAmir/coder/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/DevBytAmir/coder/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/DevBytAmir/coder/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/DevBytAmir/coder/releases/tag/v0.1.0
