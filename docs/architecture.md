# How coder works

## Why

These agents run in **autonomous ("auto") mode**: they read/write files
and make tool calls without a human approving every step. Giving an
autonomous agent container unrestricted outbound network access and a
real provider API key is a credential-exfiltration risk: anything the
agent runs can read the key out of its own environment and ship it
anywhere. `coder` closes that hole by splitting the agent container
from the only container that holds real keys and has real internet
access.

## Architecture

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

Tool containers are never on `--network host` and never hold a real
provider key. They join only `coder-net`, created with `--internal`:
no NAT, no default route, no external DNS. The only thing they can
reach is the proxy's public port (8080), using a short-lived session
token. The proxy container is additionally attached to a second,
proxy-only bridge network (`coder-egress`), which is its sole route to
upstream providers (and to the host, e.g. Ollama via
`host.containers.internal`). Only the proxy has real egress and real
provider keys.

The proxy's admin API (token mint/revoke/status) listens on the proxy
container's own loopback (`127.0.0.1:8787`), so nothing on `coder-net`
can reach it, and every call must also carry a per-session shared
secret (`CODER_ADMIN_TOKEN`) that exists only in the proxy container's
environment. The host CLI drives it with `podman exec coder-proxy
coder proxy-admin ...`. Real keys and the admin secret are passed to
podman by variable name only, never on its command line.

## Threat model

**What `coder` mitigates:** credential exfiltration by an autonomous
agent. The agent container has no real API key and no route to the
open internet: only a session token scoped to the proxy, over an
`--internal` podman network with no egress. Even a fully compromised
or malicious agent process inside that container cannot read or
exfiltrate a real provider key, because it never has one, and cannot
reach arbitrary hosts, because its only network is `--internal` and
`--network host` is never used for tool containers.

**What `coder` does not mitigate:** anything inside the sandboxed
filesystem the agent is given. `coder` does not sandbox the agent's
file access within `/workspace` beyond what podman/rootless
containers already provide; that isolation is podman's job, not
`coder`'s. If you mount sensitive host paths into a tool container,
or run a tool with more filesystem access than it needs, `coder`
won't stop the agent from reading or modifying that data. Scope what
you mount accordingly.

**Who is trusted:** whoever runs the `coder` CLI on the host, whether
that's you or a script or agent (such as a Claude Code session) driving
it. The host side can read the secrets file and run podman directly, so
`coder` protects keys from the agent *inside* the sandbox, not from its
caller. See [Scripts and agents](automation.md).

See [SECURITY.md](../SECURITY.md) for the formal statement.
