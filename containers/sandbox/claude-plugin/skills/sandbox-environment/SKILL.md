---
name: sandbox-environment
description: Use at the start of a task, or when a command fails with a network, permission or "command not found" error, to learn what this sandbox has and lacks.
---

# The coder sandbox

You run in a rootless container. The project is mounted at `/workspace` and its files are the user's real files.

## Have
`git`, `rg`, `fd`, `jq`, `node`, `npm`, `npx`, `python3`, `pytest`, `uv`, `make`, `patch`, `diff`, `tree`, `less`, `file`, `zip`, `unzip`.

## Lack
- Internet. `pip install`, `npm install`, `git fetch`/`push` and `curl` to outside sites all fail. Do not retry them.
- Compilers for C, Rust, Go or Java, and Docker or podman.

## When something fails
1. Network error: the sandbox has no internet. Use what is in the project (`node_modules/`, `.venv/`). If a dependency is missing, name it and tell the user to install it on the host.
2. "command not found": check with `command -v <name>`. If it is not in the Have list, say so.
3. "requires approval": do not retry. Tell the user the exact command.
4. Limits are not a reason to refuse the whole task. Do the part you can and say what you could not do.
