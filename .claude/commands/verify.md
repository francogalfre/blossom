---
description: Run generate, build, lint and test through turbo and summarize failures
allowed-tools: Bash(bunx turbo *)
---

Run the full verification pipeline from the repository root:

```sh
bunx turbo run generate build lint test --continue
```

Then report:

1. One line per task that failed, as `workspace#task`, with the first real error (file, line and message), not the surrounding log noise.
2. Whether each failure is a compile error, a lint or format error, an unused-code finding (clippy, cargo-machete, knip, periphery), a naming violation or a failing test.
3. The smallest fix for each failure.

If everything passes, say so in one line. Do not fix anything unless asked.
