# GitHub Actions is read through the user's own `gh`

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Context

The first CI/CD service is GitHub Actions. An adapter needs the runs of the user's repositories and the jobs of each run, and GitHub gives them only to a caller that is signed in. Blossom must never store a token in plain text, and it shows pipelines without driving them.

## Decision

The adapter holds no token. It runs `gh`, the GitHub command line the user already signed in to, as a subprocess: `gh run list` and `gh run view`, with `--json`, and nothing else. It polls each repository the user names every sixty seconds, one poll after the other. It never writes to GitHub: approving, re-running and cancelling happen in the browser, on the page of the run.

## Consequences

- No secret enters Blossom, its configuration or its logs. `gh` keeps the token in the keychain, and signing in or out is the user's business with `gh auth`.
- The user needs `gh` installed and signed in. Without it the adapter says why on standard error and shows nothing.
- A run shows up within a minute, not at once. Nothing GitHub offers pushes the jobs of a run to a local process: `gh event listen` is a preview limited to pull requests that creates a subscription on GitHub, and a webhook needs a server GitHub can reach.
- Each poll costs one request for the list and one for each run that is not settled, out of the 5000 an hour GitHub allows a user.
- Rejected: a token the user pastes into Blossom, which Blossom would have to keep; the GitHub API called directly, which needs that token; `gh event listen`, for the reasons above; approving a review from the notch, which writes to GitHub.
