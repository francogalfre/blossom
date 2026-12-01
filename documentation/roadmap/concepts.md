# Concepts shown in public

The teaser shows notch views that do not exist and are not specified. People will ask for them. This page says what each one is and where it would belong, so nobody mistakes the film for a specification.

None of these is a task. Before building one, write its specification in the phase named here and get the owner's answer on the questions it raises.

| View in the teaser | What it shows | Where it would belong |
|---|---|---|
| Question | An agent asks something and offers numbered options | Specified, after research, while the owner was away: [questions.md](questions.md). A question is a request; Claude Code's `AskUserQuestion` can be answered from a hook, Codex and Gemini CLI cannot |
| Review | An agent is done; a short diff with Approve and Open | Detail, phase 6, once the protocol carries changes |
| Six agents | One card per working session, with a progress bar | Peek, phase 6, as a second layout |
| Deploy | The stages of one Vercel deploy | Pipelines, phase 8 |
| Workflow run | The jobs of one GitHub Actions run | Pipelines, phase 8 |
| Pull request | Checks, reviews and a Merge button | Plugins, phase 9. Merging from the notch breaks "Blossom shows, the service acts" in [../decisions/pipelines.md](../decisions/pipelines.md) and needs a decision |
| Issues | Linear issues assigned to the user | Plugins, phase 9 |
| Error | A new Sentry issue | Plugins, phase 9. A plugin cannot raise anything by itself today; see [../decisions/contributions.md](../decisions/contributions.md) |
| Usage | Tokens and spend per agent | Plugins, phase 9; it is the example plugin proposed in [plugins.md](plugins.md) |
| Integrations | Every agent, service and plugin in a grid, with "Build your own" | Settings, with the Agents and Plugins panes |

The film uses the marks of Vercel, GitHub, Linear and Sentry. No integration with them exists.

Two things in the film are decided and are in the design: every shape is centered on the notch, and toast text is centered. See [../decisions/centered.md](../decisions/centered.md).
