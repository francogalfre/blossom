# The command shortcut is a Carbon hot key

**Status:** accepted

## Context

The command bar opens with a global shortcut, from any app and from a full screen app. The maintainer decided that it is registered only with a system call that needs no Accessibility permission and raises no dialog; if no such call existed, the bar would stay reachable from the context menu instead. The preference stores the name of the key, such as `Space` or `K`, as the recorder of the platform layer saw it, and the system registers a key code.

## Decision

- **The call.** `RegisterEventHotKey` of the Carbon event manager, with `kEventHotKeyExclusive`. It needs no permission and shows nothing; the system sends Blossom one event per press, also while another app is active or in full screen. Its header does not deprecate it, and it is what menu bar apps use for the same purpose.
- **Taken.** With the exclusive option the system refuses the registration while any other app holds the same key and modifiers as a hot key, exclusive or not, as the header of the option says. Blossom reports it as taken: the Shortcuts pane says another app uses it. An app that registers it later, without the option, is accepted by the system and gets no press while Blossom holds it. A stored shortcut that is taken at launch is tried again only when it changes or Blossom starts again. A recorded one that is taken is not stored, but this is reasoned and not tried by hand: another app's hot key probably takes the press before the settings window does, as the system's own shortcuts do in [recording.md](recording.md), so such a shortcut would simply not be recorded.
- **The key code.** The platform layer looks it up from the stored name: the names it gives itself, such as `Space`, `↩` or `F5`, map back to their code, and any other name is the key that types that character on the current keyboard layout, with or without shift. The preference keeps only the name, so the configuration file does not change and nothing in the core reads a key code. A name the current layout cannot type registers nothing.
- **What the core holds.** Whether a shortcut can be global: it must hold `⌘`, `⌃` or `⌥`. The recorder already requires it, and the core keeps a hand-edited file from registering a bare key that would take every press of it away from every app. The app asks the core through the bridge before it registers a stored shortcut; a recorded one already holds a modifier, by the rule of the recorder.
- **Recording.** While the Shortcuts pane records, the shortcut is not registered, so pressing it records it instead of opening the bar.
- **Tests.** The rule of what is registered, changed or reported is `GlobalShortcut`, which takes a registrar; the tests give it one that registers nothing with the system. Only the composition root creates the Carbon one.

## Consequences

- Changing the shortcut in settings takes effect at once, and nothing is asked of the user.
- An app that takes keys with an event tap is not detected, and may act on the same press.
- A key that the current layout cannot type registers nothing, and nothing says so.
- The key code follows the layout of the moment the shortcut is registered. Changing the keyboard layout does not register it again until the next change of the shortcut or the next launch.
- Rejected: a global key monitor of AppKit, which needs the Accessibility permission and sees every key the user types.
- Rejected: storing the key code next to the name. It changes the configuration file, and an older version that keeps unknown keys would leave the code of an earlier key beside a new name.
