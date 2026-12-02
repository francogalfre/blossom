# The host asks a plugin only when the user does something

**Status:** accepted

## Context

[contributions.md](contributions.md) says a plugin never does anything by itself: the user asks, the plugin answers. That leaves when exactly the host calls each export, what happens to a plugin that does not answer, and where time comes from, since [modes.md](modes.md) keeps the clock out of the core. Each choice below is the most conservative option. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

Every call to a plugin follows from something the user did, and the rule that says so is a pure function in the application layer, `tasks`, next to the reducer. The host only carries the calls out. The one exception is a wake, [alerts.md](alerts.md): a plugin of version 2 the user granted Alerts is asked `wake` once at the time of the alarm it set, within the same limits as every call.

- **The indicator is asked when the user opens peek.** Only of a plugin that is loaded and on and declares one, and only while its indicator is stale. Asking makes it fresh, and a failed answer makes it stale again. Peek that opens because an agent changed something, such as a closed session that leaves detail, asks nothing.
- **Fresh until the app says the interval passed.** Each time indicators are asked the registry counts a round, and the snapshot carries it. The app holds the round for the interval of its theme and reports a signal with the round. A report for the latest round makes every indicator stale; any other is ignored. The core never reads a clock, as [modes.md](modes.md) decided.
- **A command runs when the user picks it**, and only a command the manifest declares. Picking one makes the indicator of that plugin stale at once, because a command is how a plugin changes what it says. The answer of the command changes nothing there: an indicator asked after the command was picked is already asked after it ran, since a plugin answers in order.
- **A grant or a revocation makes the indicator stale too.** What a plugin can say changes with what it may reach, so the next time the user opens peek asks it again, instead of a minute later. A revocation also forgets the indicator, which was read with the scope the user took back; a grant keeps it until the answer.
- **A panel is asked when it opens.** One plugin panel is open at a time. A command that answers with a panel opens that panel, if the panel of its plugin is open or if it was the last command picked and no panel was opened or closed since: a late answer never reopens what the user closed, nor replaces the panel of another plugin. A command that answers with nothing while the panel of its plugin is open makes the host ask for the panel again, so a button never leaves its own panel out of date.
- **A plugin that takes too long is cut off and is unavailable.** It keeps no indicator, its open panel says unavailable, and the registry keeps why. The next thing the user does asks it again, and an answer makes it available.
- **A call that failed costs the plugin what it remembered.** The host throws the module away after a call that failed or was cut off and loads it again for the next one. Turning a plugin off throws it away too.
- **An answer counts only for the generation it was asked in.** A plugin has a generation, raised each time it is found, described, added, turned on or turned off. An answer of another generation is dropped, and the thread of an older generation stops before its next question.
- **One thread per plugin that has been asked**, as [threads.md](threads.md) has for adapters. Questions to one plugin wait in a line of eight; one more fails at once. No plugin waits for another.
- **A panel may only name its own commands.** An answer whose buttons name a command the manifest does not declare is refused whole.

## Consequences

- A plugin that never answers costs its own thread two seconds per thing the user did, and nothing else.
- The interface reports the signal 60 seconds after each round, the token `pluginIndicatorInterval` of its theme. Until it does, an indicator stays as answered, which is the safe side of "not more often than an interval".
- Indicators are not asked again while peek stays open. They are as old as the moment peek opened.
- A plugin that shows a count and nothing else cannot refresh it by itself: nothing asks it until the user opens peek. A timer it sends moves without asking it, and a wake makes its indicator stale, see [alerts.md](alerts.md).
- The open plugin panel is in the registry, and the notch shows it as a form of its panel, `PanelForm::Plugin`; the reducer keeps the two as one and decides what opens and closes it, see The plugin panel in [../architecture/plugins.md](../architecture/plugins.md).
- Rejected: a timer in the core, which [modes.md](modes.md) already rejected for toasts.
- Rejected: asking every indicator each time peek opens, which lets a plugin be called as often as the pointer moves.
- Rejected: one thread for all plugins, where one slow plugin would delay the others by its whole time limit.
- Rejected: keeping a plugin unavailable until the user turns it off and on, which punishes one slow answer for good.
