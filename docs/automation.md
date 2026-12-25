# Scripts and agents

`coder run` normally asks `Proceed? [y/N]` before sandboxing a
directory. To drive it from a script, CI job, or another agent:

```sh
coder doctor --json                       # preflight: {"ok": bool, "checks": [...]}
coder run claude --provider anthropic -C /abs/path/to/project --yes --timeout 30m \
  -- -p "make the failing tests pass" </dev/null
```

- `--yes` / `-y` skips the prompt. It requires an explicit `-C`, and it
  never overrides the refusal of `$HOME`, `/`, and other dangerous
  directories.
- Without a terminal on stdin and without `--yes`, `coder run` fails
  with exit code 64 instead of prompting.
- Arguments after `--` go to the tool unchanged, so use the tool's own
  one-shot mode: `claude -p "..."`, `aider --message "..."
  --no-auto-commits`, `opencode run --auto "..."`, `pi -p "..."`. opencode needs
  `--auto` because the sandbox config makes edits ask first, and a
  one-shot run has no one to ask; its deny rules still apply. Redirect
  stdin from `/dev/null` so a tool that reads piped input can't block
  on it.
- `--prompt-file <file>` (or `--task-file`) gives the tool its task in
  its one-shot mode: `claude -p`, `opencode run` and `pi -p` read it on
  stdin, aider gets `--message-file`. The task doesn't appear in argv.
  It grants no permissions, so still pass what the tool needs after `--`,
  such as `--auto` for opencode, or `--yes-always` for aider. The file
  must be a regular UTF-8 file of at most 1 MiB, and can't be one of
  coder's own config files. coder keeps a private copy for the length of
  the run, so you may delete the file once the run has started.
- `--timeout <D>` (`90`, `90s`, `30m`, `2h`) stops the tool container
  once it elapses, giving it 10 seconds to exit cleanly. Podman's own
  `--timeout` is also set 30 seconds later, so the container is killed
  even if `coder` itself dies first.
- SIGINT, SIGTERM, or SIGHUP to `coder` revokes the session token and
  stops the container, even one podman is still creating.
- Each run's container is named `coder-run-<tool>-<id>` and labelled
  `coder.run`: `podman ps --filter label=coder.run` lists active runs.
- Optional per-tool resource limits in `tools.toml`, checked by
  `coder config check`: `memory = "4g"`, `cpus = 2`.

## Exit codes

| Code | Meaning |
|---|---|
| tool's own | `coder run` passes the tool's exit code through (128 + N if a signal N killed it) |
| 1 | any other `coder` error |
| 2 | invalid command-line arguments |
| 64 | confirmation required: no terminal, and `--yes` not given |
| 77 | sandbox guard refused the directory, or the prompt was declined |
| 124 | `--timeout` elapsed; the container was stopped |
| 125 | podman could not create or start the container (e.g. the image is missing) |
| 130 | interrupted (SIGINT, SIGTERM, or SIGHUP) |


Keep provider-key setup (`coder init`, editing the secrets file) with
a human: an orchestrating agent never needs to see real keys.

## Agent plugin

The `coder` plugin teaches a coding agent on the host to delegate tasks
through `coder` as described in [Scripts and agents](#scripts-and-agents).
It works in Claude Code and Codex, and adds:

- the `run-in-sandbox` skill: preflight with `coder doctor --json`, the
  right one-shot flags for each tool, what each exit code means, and
  reviewing the result with git
- a `PreToolUse` hook that keeps real provider keys out of the agent's
  context (below)

Install it in **Claude Code**:

```
/plugin marketplace add DevBytAmir/coder
/plugin install coder@coder
```

From a shell: `claude plugin marketplace add DevBytAmir/coder`, then
`claude plugin install coder@coder`.

Install it in **Codex**:

```sh
codex plugin marketplace add DevBytAmir/coder
codex plugin add coder@coder
```

Write `coder@coder` in full: Codex's built-in marketplace has an
unrelated plugin also named `coder`. Codex doesn't run a plugin's hooks
until you approve them, and asks you to review them the next time you
start it interactively.

### Permissions in Claude Code

Claude Code asks once before it uses the skill, because the skill
grants tool permissions. After you approve, its `allowed-tools` lets
the session run `coder doctor`, `coder run`, and `podman ps` without
further prompts. Combined with `--yes`, that means the session can
sandbox any directory the guard doesn't refuse without asking you.

- To skip the skill prompt too, for example in headless `claude -p`
  runs, add `Skill(coder:run-in-sandbox)` to `permissions.allow` in
  your Claude Code settings.
- To approve every run yourself instead, add `Bash(coder run *)` to
  `permissions.ask`. Ask and deny rules override `allowed-tools`.


### The hook

The plugin's hook runs `coder hook pre-tool-use` before file, search,
shell, and `apply_patch` calls, and denies:

- reading, editing, or searching `~/.config/coder/secrets.env` or the
  rest of the coder config directory, apart from `providers.toml`,
  `tools.toml`, `models/`, and `opencode.jsonc`; in shell commands, a path
  through one of these that uses `..` is denied too
- `coder init`
- `podman exec`, `inspect`, or `cp` on `coder-proxy`, and reading
  `/proc/<pid>/environ`, which would print the proxy's environment

The agent sees the reason and is told to ask you instead. The hook runs
`coder hook pre-tool-use`, so `coder` must be on `PATH`; if it isn't, the
agent reports a hook error and carries on. It is a guardrail against
accidents, not a security boundary:
it matches known paths and commands, and it protects only the default
secrets file, not one passed with `--secrets-file`. See the trust
boundary in [SECURITY.md](../SECURITY.md).
