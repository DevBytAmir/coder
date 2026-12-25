---
name: choose-the-right-tool
description: Use when unsure which tool to call, or about to describe a command or a file edit in text instead of doing it.
---

# Pick the tool, then call it

You have four tools. Call one; do not write the command as text.

| You want to | Tool | Example |
|---|---|---|
| Run a command, list files, run tests, search with `rg` | Bash | `Bash(command="python3 -m pytest")` |
| See what is in a file | Read | `Read(file_path="/workspace/calc.py")` |
| Change part of an existing file | Edit | `Edit(file_path=..., old_string=..., new_string=...)` |
| Create a file or replace one entirely | Write | `Write(file_path=..., content=...)` |

## Rules
- Explore first: `Bash(command="ls")`, or `rg` for a name, then Read the file.
- Read before you Edit. `old_string` must match the file exactly and appear once; copy it from the Read output.
- Search with `rg "text" .` or `fd name` through Bash.
- One step at a time: call a tool, read the result, then decide the next step.
- Writing `!command` or a code block does nothing. Only a tool call acts.
