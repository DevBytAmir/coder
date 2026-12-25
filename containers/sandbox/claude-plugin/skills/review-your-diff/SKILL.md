---
name: review-your-diff
description: Use after finishing edits and before you report, to check that the change matches the task and nothing extra changed.
---

# Read your own change

1. `Bash(command="git diff")` and read every line.
2. Check each changed line serves the task. Undo anything that does not.
3. Look for leftovers: debug prints, commented-out code, stray files from `git status`.
4. Confirm the files changed are only the ones the task allows.

Report the files changed and the checks you ran.
