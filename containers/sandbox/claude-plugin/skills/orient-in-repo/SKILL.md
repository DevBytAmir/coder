---
name: orient-in-repo
description: Use at the start of a task in an unfamiliar project, before reading or editing code, to find the layout and the test command.
---

# Orient yourself first

Do this in a few tool calls, then stop exploring.

1. `Bash(command="ls -la")` and `Bash(command="git log --oneline -5")` for the layout and recent work.
2. Read `README*`, `CLAUDE.md` or `AGENTS.md` if they exist.
3. Find how tests run: `package.json` scripts, `Makefile`, `pyproject.toml`, or a `tests/` folder.
4. Search for the thing the task names: `rg "name" .` or `fd name`.

Then say in one line what the project is and how you will check your work. If the task already names the files and commands, skip this and start.
