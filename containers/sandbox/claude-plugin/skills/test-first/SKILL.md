---
name: test-first
description: Use when adding behavior or fixing a bug in a project that has tests, to write a failing test before the fix.
---

# Failing test first

1. Find where similar tests live and copy their style.
2. Write one small test for the behavior you want.
3. Run it and watch it fail for the right reason.
4. Write the smallest code that makes it pass.
5. Run the whole test suite, not just the new test.

If the project has no tests or no test runner, say so and verify with a direct command instead.
