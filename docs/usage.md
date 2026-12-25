# Usage

```
coder build                          # build/rebuild coder-sandbox and coder-proxy images
coder proxy up [--secrets-file P]    # start the proxy container (defaults to ~/.config/coder/secrets.env)
coder proxy down                     # stop it
coder proxy status                   # is it running, which providers have keys loaded
coder run <tool> [-C dir] [--provider X] [--model Y] [--yes] [--timeout D] [--dry-run] [-- <tool-args...>]
coder models refresh <provider>|--all [--secrets-file P]  # fetch + filter a provider's models
coder models list <provider>         # print a provider's refreshed model ids
coder config check                   # validate providers.toml/tools.toml, no live key needed
coder doctor [--json]                # check podman, images, file locations, proxy, secrets file, PATH, provider reachability
coder completions <shell>            # print a completion script (bash/zsh/fish/...)
coder init                           # interactive first-run setup wizard
coder hook pre-tool-use              # hook for coding agents (see docs/automation.md)
```

`coder build` builds from the coder checkout you run it in. Anywhere
else, for example with a standalone binary from the install script, it
downloads this version's source into `~/.local/share/coder/source/` the
first time and reuses it after; `--fetch` downloads it again, and
`--source-dir <path>` builds from a checkout elsewhere.

## What's in the sandbox

The `coder-sandbox` image is Debian with Node.js 22, and has:

- the agents: aider, opencode, Claude Code, and Pi
- for Claude Code, a short system prompt tuned for small models and a plugin of
  ten skills (`/etc/coder/claude-plugin`). `claude` uses neither; the
  `claude-remote` tool in `tools.toml` turns both on, for open models with large
  windows behind an Anthropic-format endpoint such as OpenRouter's
- `git`, `rg` (ripgrep), `fd`, `jq`, `curl`, `make`, `patch`, `diff`,
  `tree`, `less`, `file`, `ps`, `zip`, `unzip`, `xz`
- `node`, `npm`, `npx`, `python3` (with `venv`), and `uv`
- language servers for TypeScript and Python, which opencode uses to show
  the agent type errors after each edit

It has no compilers for C, Rust, Go, or Java, and no container runtime.

There is no internet access inside it, so nothing can be downloaded:
`npm install`, `pip install`, `uv sync`, and new crates all fail. Install the
project's dependencies on the host before `coder run`; `node_modules/`,
`.venv/`, and the like are in the project folder, so the agent can use them.

Each agent is told this at startup, from `/etc/coder/AGENTS.md` in the image:
opencode reads it as its global rules, Claude Code as system-wide memory,
and aider as read-only context. The image also turns off the update checks,
analytics, and downloads the agents would otherwise try at startup.

## Where coder keeps things

| Path | What | Who writes it |
|---|---|---|
| `~/.config/coder/providers.toml`, `tools.toml` | providers and tools | created with defaults on first use; you edit them |
| `~/.config/coder/secrets.env` | provider API keys (`chmod 600`) | you, or `coder init` |
| `~/.config/coder/models/<provider>.json` | each provider's refreshed model list | `coder models refresh` |
| `~/.config/coder/opencode.jsonc` | opencode's model picker, built from those lists | `coder models refresh`; `coder build` bakes it into the sandbox image |
| `~/.config/coder/pi-models.json` | Pi's model picker, built from the same lists | `coder models refresh`; `coder build` bakes it into the sandbox image |
| `~/.local/share/coder/source/<version>/` | container files and source the images are built from | `coder build`, outside a checkout |

`coder doctor` prints the ones in use. Everything under
`~/.local/share/coder` can be deleted; `coder build` downloads it again.

The proxy reads the same `~/.config/coder/providers.toml` as the host
CLI: `coder proxy up` bind-mounts it read-only into the container, so
edits take effect on the next `coder proxy down && coder proxy up`.

`coder run` resolves the project directory (git-root detection), runs
a sandbox-guard confirmation before touching podman (refuses `$HOME`,
`/`, etc.), auto-starts the proxy if it isn't already running, mints
a session token, and launches the requested tool container against
the proxy.
