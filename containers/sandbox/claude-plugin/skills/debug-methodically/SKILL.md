---
name: debug-methodically
description: Use when a test fails or a command errors and you need to find the cause before changing code.
---

# Debug in order

1. Reproduce: run the failing test or command and read the whole error, not the last line.
2. Find where it happens: open the file and line named in the error.
3. State one cause in one sentence, then check it by reading the code or printing a value.
4. Make the smallest change that fixes that cause.
5. Run the same test again. If it still fails, go back to step 1 with the new error.

Do not change several things at once. After three failed fixes, stop and tell the user what you tried and what you saw.
