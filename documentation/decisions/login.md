# Blossom opens at login only after the user turns it on in settings

**Status:** accepted

## Context

Opening at login was on by default and never asked, and the app told the system only when the switch changed. So a fresh install showed the switch on without being a login item. Closing that gap by registering at the first launch would put an app the user just met among the things the Mac starts by itself.

A development run is also a launch. `bun run dev`, a test or an agent that starts the app must never change the login items of the Mac it runs on.

## Decision

The maintainer decided it.

- **Off by default.** The preference starts off. It turns on only when the user turns the switch on in the General pane of settings. First launch does not offer it.
- **A release build reconciles at launch.** When it starts, it makes the login items say what the switch says: it adds Blossom when the switch is on and the system does not have it, and takes it out when the switch is off and the system has it.
- **Only a release build reconciles.** Every other build tells the system only when the switch changes while it runs. A build is a release build when it is compiled with the `RELEASE` condition, which `apps/macos/project.yml` sets for the Release configuration and for nothing else. `bun run build`, `bun run dev` and the tests use Debug, so a build that lacks the condition, for whatever reason, does not reconcile.

## Consequences

- A fresh install is never a login item until the user says so.
- This replaces one clause of [launch.md](launch.md): opening at login is not offered at first launch. An earlier build offered it in the last step of the introduction; the maintainer moved it to the General pane only, and the third step teaches the shortcut, see [introduction.md](introduction.md).
- The switch wins when the two disagree. A user who takes Blossom out in the login items of System Settings while the switch is on gets it back at the next launch of a release build; turning the switch off keeps it out. Reconciling is the maintainer's decision; which side wins is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).
- An item the system holds for the user to approve counts as there, so Blossom does not ask again at every launch.
- The two lines above are reasoned from the documentation of `SMAppService`, and not tried by hand: the repository builds no release yet, so the reconciling path has only run in tests, with the system behind closures. Which status the system reports after the user removes the item, and for an ad hoc signed app, is checked by hand with the first release build; the check is in [../roadmap/distribution.md](../roadmap/distribution.md).
- When the system refuses to add or remove the item, the switch stays as the user set it and the General pane says so. A request that fails counts as refused only when the system does not have what the switch says: adding an item that is already there, or removing one that is already gone, fails too and is no refusal.
- The note is about the last request of this run. An item the system holds for the user to approve counts as there, so after a restart the note is gone although the user has not approved it; and approving it in System Settings while Blossom runs does not take the note away until the switch changes.
- A release build reconciles whoever starts it, also an agent that builds one to try it. Nothing but the build configuration tells the two apart.
- A configuration file written before this decision may say `"opensAtLogin": true` without the user having chosen it, because the file stores every preference once one changes. No release was published before it, so no such file comes from a release.
- Rejected: registering at the first launch, which is what on by default would need to be true.
- Rejected: reconciling in every build. A debug build run by a developer or an agent would register itself.
- Rejected: reconciling unless the build says `DEBUG`. A build that lost that condition would reconcile without anyone having asked for it.
