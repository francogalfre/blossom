# The system's shortcuts are turned off while recording only if that needs no permission

**Status:** accepted

## Context

While the Shortcuts pane records the command shortcut, the system should act on most of its own shortcuts, such as the one of Spotlight, before Blossom sees the key press. That is reasoned from how macOS delivers keys and not tried by hand, see [../roadmap/settings.md](../roadmap/settings.md). So the sentence that says why such a shortcut is refused shows only for the system shortcuts that do reach the app.

## Decision

The maintainer decided it. Blossom turns the system's shortcuts off only while the global shortcut is being recorded, and always turns them back on, also when the recording is cancelled or the app quits in the middle. If the only way to do it needs a permission of the system that raises a dialog, it is not built: the limit is written down and the sentence that refuses a shortcut stays.

### As of December 2026: not built

The public call that turns off the hot keys of Keyboard settings is `PushSymbolicHotKeyMode` of Carbon, with `PopSymbolicHotKeyMode` to turn them back on.

- **Its header.** `CarbonEvents.h` of the macOS SDK says an application is only allowed to disable hot keys while "Enable access for assistive devices" is on, and that without it the call still returns a token and the mode does not change.
- **Its code.** The call was read in HIToolbox on macOS 26.3.1, disassembled and not run. The mode is set to none unless the process passes the check that `AXIsProcessTrusted` makes, which is the Accessibility permission of Privacy & Security. So the old checkbox is that permission today. The same reading found that a call without the permission reports an attempt to control the computer to the system.
- **Not done.** The call is not tried by hand with and without the permission, and nothing was read on macOS 14, the oldest version Blossom supports. Seeing its effect takes real key presses.

Blossom has no other use for that permission in settings, and asking for it raises a dialog of the system and a visit to System Settings. So recording stays as it is: the system's own shortcuts keep working while it records, and one of them is refused with the sentence under the group when its key press reaches Blossom.

## Consequences

- Pressing a system shortcut while recording triggers it, as anywhere else, for the shortcuts the system acts on first. Nothing is recorded then and no sentence shows.
- Recording asks for no permission.
- If the evaluation above stops being true, the rule already says to build it, and it is small: push the mode when the recorder starts and pop it in the one place every recording ends. The header says the system undoes the mode by itself when the app is no longer in front or exits, which would cover a quit in the middle.
- Rejected: asking for the Accessibility permission to record one shortcut.
- Rejected: an event tap that swallows the keys while recording. It needs the same permission.
- Rejected: the presentation options of the application. They are public and need no permission, but they are a fixed set, about switching apps, the Dock and the menu bar, with nothing for the hot keys of Keyboard settings.
- Rejected: calling `PushSymbolicHotKeyMode` anyway. It changes no hot key without the permission, and by the reading above the check itself reports the attempt to the system.
- Rejected, for the maintainer to confirm: calling the window server directly, with the private `CGSSetGlobalHotKeyOperatingMode` that the public call uses after its check. The same reading found no check of the permission on the server's side, so it may work without one; it is not tried by hand. It is private and can break with any release of macOS. It is an open question in [../roadmap/README.md](../roadmap/README.md).
