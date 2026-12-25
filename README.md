<div align="center">

# coder

**Run AI coding agents in a sandbox, without giving them your API keys.**

[![Release](https://img.shields.io/github/v/release/DevBytAmir/coder?style=flat-square)](https://github.com/DevBytAmir/coder/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/DevBytAmir/coder/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/DevBytAmir/coder/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/DevBytAmir/coder?style=flat-square)](LICENSE)

<img src="docs/demo.gif" alt="opencode in the coder sandbox: its only key is a session token, curl cannot reach the internet, and it still fixes and tests the bug in calc.js" width="820">

</div>

`coder` starts aider, opencode, Claude Code, or Pi in a rootless podman
container against your project. The agent talks to your LLM provider
(Anthropic, NVIDIA NIM, Ollama, OpenRouter) through a proxy that holds
the real keys. The agent only ever gets a short-lived session token, and
has no route to the internet.

- **Keeps real API keys out of the agent.** Anything the agent runs can
  read its own environment; there is no real key in it to steal.
- **Cuts the agent off from the internet.** Its network has no route
  out. Only the proxy can reach providers.
- **Works with the agents you already use.** `coder run aider`,
  `coder run opencode`, `coder run claude`, with any configured provider.
- **Works in scripts and CI.** `--yes`, `--timeout`, a JSON preflight
  (`coder doctor --json`), and documented exit codes.
- **Ships a plugin for Claude Code and Codex.** It teaches a host agent to
  hand tasks to a sandboxed one, and stops it reading your secrets file.

## Install

Needs [Podman](https://podman.io). Then:

```sh
# Linux and macOS
curl -fsSL https://raw.githubusercontent.com/DevBytAmir/coder/main/scripts/install.sh | sh
```

```powershell
# Windows
irm https://raw.githubusercontent.com/DevBytAmir/coder/main/scripts/install.ps1 | iex
```

Both download a prebuilt binary from the
[latest release](https://github.com/DevBytAmir/coder/releases/latest) and
check it against `SHA256SUMS.txt`. [SETUP.md](SETUP.md) covers each platform,
WSL2, and building from source.

## Quick start

```sh
coder init                          # pick providers and store their keys
coder build                         # build the sandbox and proxy images
coder run aider -C ~/path/to/project
```

`coder init` writes the keys to `~/.config/coder/secrets.env` (`chmod 600`);
you can also write that file yourself, one `NAME=value` per line. `coder run`
starts the proxy if it isn't running and asks before it sandboxes a folder.

The sandbox has no internet access, so install the project's dependencies
on the host first (`npm install`, `uv sync`, ...): the agent uses what's in
the project folder. [What's in the sandbox](docs/usage.md#whats-in-the-sandbox)
lists the tools it has.

## How it works

```mermaid
flowchart LR
    host["host<br/>coder CLI"]

    subgraph net["coder-net · podman --internal · no egress"]
        tool["tool container<br/>aider / opencode / claude"]
        proxy["proxy container<br/>coder proxy-serve"]
    end

    subgraph egress["coder-egress · proxy-only route out"]
        up["providers<br/>Anthropic, NIM, Ollama, OpenRouter"]
    end

    host -- "launches tool, passes session token + proxy URL" --> tool
    host -- "admin: podman exec coder-proxy" --> proxy
    tool -- "session token only (port 8080)" --> proxy
    proxy -- "real provider keys" --> up
```

The tool container joins only `coder-net`, a podman `--internal` network
with no route out, and can reach nothing but the proxy. The proxy checks
the session token, swaps in the real key, and forwards the request. The
token is revoked when the run ends.

`coder` protects your keys from the agent inside the sandbox. It doesn't
limit what the agent does to the project folder you give it, and it
doesn't protect the keys from whoever runs `coder` on the host. See
[the threat model](docs/architecture.md#threat-model).

## Agent plugin

The `coder` plugin teaches Claude Code or Codex on your machine to hand
tasks to a sandboxed agent through `coder`, and blocks it from reading your
secrets file.

```sh
# Claude Code
claude plugin marketplace add DevBytAmir/coder
claude plugin install coder@coder

# Codex
codex plugin marketplace add DevBytAmir/coder
codex plugin add coder@coder
```

Write `coder@coder` in full: Codex has an unrelated built-in plugin also
named `coder`. [The agent plugin](docs/automation.md#agent-plugin) covers
what it allows and what its hook blocks.

## Documentation

| Document | Covers |
|---|---|
| [SETUP.md](SETUP.md) | Installing on Linux, macOS, Windows, and WSL2; providers and keys |
| [docs/usage.md](docs/usage.md) | Every command, what's in the sandbox, and where coder keeps its files |
| [docs/automation.md](docs/automation.md) | Running coder from scripts, CI, and other agents; exit codes; the agent plugin |
| [docs/architecture.md](docs/architecture.md) | Why coder exists, how the networks and proxy fit together, and the threat model |
| [SECURITY.md](SECURITY.md) | The security boundary, and how to report a vulnerability |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each release |

## Contributing

Bug reports and pull requests are welcome; see
[CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, as
described in [SECURITY.md](SECURITY.md).

## License

Apache-2.0, see [LICENSE](LICENSE).
