---
name: verify-before-reporting
description: Use after changing code and before telling the user it works, is fixed, or passes.
---

# Prove it before you say it

1. Run the project's real check with Bash: `python3 -m pytest`, `npm test`, or `make test`. Prefer the project's own command over running a single file.
2. Read the output. Passing means the output says so.
3. If the check fails, read the error, fix the cause, and run it again.
4. If you cannot run a check (it needs approval, or a tool is missing), say that in your report. Do not claim success.

## Report format
- What you changed, with `file_path:line_number`.
- The check you ran and its result, quoted briefly.
- Anything you could not verify.
