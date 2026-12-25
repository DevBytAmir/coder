---
name: git-safety
description: Use when you are about to run any git command, to keep the user's history and remotes untouched.
---

# Git rules

- Read freely: `git status`, `git diff`, `git log`, `git show`.
- Do not run `git commit`, `git push`, `git reset`, `git checkout .`, `git clean`, `git rebase` or `git stash` unless the task asks for it.
- There is no network, so `git push`, `git fetch` and `git clone` will fail. Do not retry them.
- Leave the user's changes alone. If the working tree already has edits you did not make, mention it and do not discard them.
- If the task asks you to commit, write a message that says what changed and why, in one short line.
