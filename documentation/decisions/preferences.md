# The core owns the preferences and writes them itself

**Status:** accepted

## Context

Settings need somewhere to live. `UserDefaults` is the habit on macOS, but a preference such as "hide until something needs you" changes what the notch does, and a rule that reads it would then live in Swift, or the core would have to be told every value by the app. Windows and Linux would each store the same choices again.

## Decision

The preferences are part of the notch state. The configuration file of [configuration.md](configuration.md) gains a `preferences` object next to `adapters`. The core reads it at start, changes a preference only through the `ChangePreference` intent and the reducer, writes the file through the configuration store port whenever the preferences of the state changed, and delivers them to observers in every snapshot. The app never reads or writes the file, and keeps no preference of its own.

- **Defaults live in the core.** A missing file, a file without `preferences` and a preference the file does not name all yield the default of the specification.
- **The file keeps what the core does not understand.** Writing sets the preferences this version knows and leaves every other key as it was, inside `preferences` and outside it, so a file written by a newer Blossom, or by hand, loses nothing. The keys come back in alphabetical order.
- **The write is whole or absent.** The core writes a temporary file next to the configuration, flushes it to the disk and renames it over it. A configuration that is a link to a file elsewhere stays a link: the file it points to is the one replaced.
- **The write happens while the state is locked**, like the observers, so two changes are stored in the order they were made.
- **Words.** The row labeled Theme stores a *scheme*, because [theme](theme.md) already names the place visual values live. The row labeled Show on stores a *screen*.

## Consequences

- A rule that depends on a preference is written once, in the core, with reducer tests.
- The preferences an app needs to draw, such as the scheme and the accent, arrive with the rest of the snapshot. The accent is a name: its color is a theme token.
- What the system must be told, such as opening at login, is applied by the platform layer of each app when the snapshot says the preference changed. For opening at login a release build also applies it when it starts, see [login.md](login.md).
- A value the core does not know, such as an accent that does not exist, makes the file invalid, and the app quits at launch with the error, as it does for a file that is not JSON.
- A write that fails does not undo the change: the preference holds until the app quits. The store reports the failure, the notch puts it in the state through an event, and the settings window says "Not saved". The state remembers which part is behind, the preferences, the list of adapters or the settings of the plugins, and the next change writes that part again with its own; the notice leaves once nothing is behind.
- An event from an adapter waits while a preference is being written. Preferences change when the user clicks, so this is rare and short.
- Rejected: `UserDefaults` in the app, which splits the rules between two languages.
- Rejected: a second file for the preferences. One file is one thing to find, back up and reset.
- Rejected: rewriting the whole file from the typed configuration, which would drop every key this version does not know.
