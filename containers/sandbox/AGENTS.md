# You are in a coder sandbox

These facts about your environment save you wasted steps:

- The project is mounted at `/workspace`. Changes you make there are the
  user's real files.
- There is no internet access. `curl`, `git fetch`/`push`, `npm install`,
  `pip install`, `uv sync`, `cargo build` with new crates, and anything else
  that downloads will fail. Don't retry them. Use what is already in the
  project (`node_modules/`, `.venv/`, vendored code), and if a dependency is
  missing, say which one so the user can install it on the host.
- Your API key is a session token for coder's proxy, not a real provider key.
- Available: `git`, `rg` (ripgrep), `fd`, `jq`, `node`, `npm`, `npx`,
  `python3`, `pytest`, `uv`, `make`, `patch`, `diff`, `tree`, `less`, `file`, `ps`,
  `zip`, `unzip`, `xz`, `curl` (for local use only).
- Not available: compilers for C, Rust, Go, or Java; Docker or podman.
- Run the project's own tests to check your work, for example `npm test`,
  `python3 -m pytest` (if the project has a `.venv`, use
  `.venv/bin/python -m pytest`), or `make test`.
