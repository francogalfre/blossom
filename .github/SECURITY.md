# Security

## Reporting a problem

Report it privately, through GitHub: open the Security tab of the repository and choose "Report a vulnerability". Only the maintainer sees the report. Do not open a public issue, pull request or discussion for it.

Say what an attacker needs and what they get, the version or commit, and the steps that show it. Say what you reproduced and what you only read in the code: both are welcome, and they are not the same. A report written with an AI assistant is fine when you checked it yourself.

## Versions

Blossom has no release yet. Only the latest `main` is looked at.

## What counts

Blossom answers permission requests for coding agents, runs plugins in a sandbox and installs plugins and adapters from a signed catalog, so these matter most:

| Area | For example |
|---|---|
| Hooks and sockets | Another user of the Mac reads a hook payload, or answers a permission request |
| Plugins | A plugin reaches a host, a path or a token it was not granted, or leaves its limits |
| Catalog | Blossom installs a module or an adapter the maintainer did not sign, runs a revoked one, installs an older version, or accepts an older index |
| Tokens | A token kept in the Keychain reaches a plugin, the configuration file or a log |
| Adapters | An adapter of this repository runs a command or allows a request nobody approved |

Some limits are known and written down, such as what a process that runs as you can already do. Read [the decisions](../documentation/decisions/README.md) and the known gaps in [the roadmap](../documentation/roadmap/README.md#known-gaps) first. A way past one of them is still worth reporting.

Out of scope: problems of the tools Blossom watches, such as Claude Code or `gh`, which go to their own projects, and the terms of the logos, which [trademarks.md](../documentation/trademarks.md) covers.

## What happens next

The maintainer answers in the report, as soon as one person can. A confirmed problem is fixed in the temporary private fork GitHub gives the advisory, then published as a GitHub security advisory with the fix. You are credited in it unless you ask not to be.
