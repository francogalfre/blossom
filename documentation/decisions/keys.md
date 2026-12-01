# Keys reach the notch only while the pointer armed it

**Status:** accepted

## Context

[focus.md](focus.md) says the notch never takes keyboard focus by itself, and the first panel obeyed by never being able to become key. The request panel is answered with single keys: a letter, `Tab`, `esc`. A window that can never be key receives none of them, and a window that takes them on its own lets a keystroke meant for another app approve a request. The same holds for the mouse: a panel that opens under the pointer must not catch a click that was meant for the app below.

## Decision

The notch panel may become key only while it is armed, and it arms only after an explicit interaction.

- **Region.** Presentation reports the bounding rectangle of the visible shape while it shows more than the bare notch, the ear or a panel, whether a panel that takes keys is open, and its subject: an opaque name for what the panel asks. With only the notch, while the notch is hidden, or while a toast is shown, there is no region: the window ignores the mouse everywhere and watches nothing. Until phase 6 the region existed only while a request was pending; the ear needs it always, because the core, not the app, knows what the pointer opens there.
- **Mouse.** The window takes the mouse only while the pointer is inside the region and has moved there. A region that appears or grows under a resting pointer keeps ignoring the mouse until the pointer moves, so a click on its way to the app below still reaches it. A region that changes under an engaged pointer keeps the mouse.
- **Arming.** The pointer enters the region from outside and stays inside for a dwell, or a click lands inside it. Entering means real movement from outside to inside; the top edge of the screen counts as inside. Movement inside a region that appeared under the pointer arms nothing: the user clicks, or leaves and enters again.
- **A panel that opens by itself.** The ear takes no keys, so a pointer may rest on it engaged while nothing can be answered. When a panel that takes keys then opens by itself, as the request panel does when a request arrives, that engagement is dropped: the panel takes neither the mouse nor the keys until the pointer moves and clicks, or leaves and enters again. The core says whether the pointer opened the request panel, presentation adds that peek never opens with a click, and both reach the platform layer with the region as one flag. A panel the pointer opened, such as a request that was put off, keeps the engagement that opened it.
- **Rest.** A pointer that has stayed engaged for the hover delay rests, and one that has then stayed outside the region for the leave delay has left. Both are reported to the core, which opens and closes peek. Resting arms nothing, and the engagement that led to the rest does not survive into peek: peek grows under a resting pointer, which is not a hover. Its keys arm after a click inside it, or after the pointer leaves and enters again and stays for the dwell. Without this a pointer parked on the ear would open peek and take the keyboard 400 ms later with no further movement. While only the ear is drawn the region is the ear, without the notch beside it, so a pointer parked under the notch rests on nothing. The two delays are motion tokens, and the rule is a second pure value type, `PointerRest`, with tests.
- **Dwell.** Entering engages the pointer at once, which is what opens a panel that was put off, but it arms only after the pointer has stayed inside a region that takes keys for 400 ms. Moving inside neither shortens the dwell nor starts it again; leaving ends it, and the next entry starts a new one. A pointer that crosses the panel on its way elsewhere therefore arms nothing. A click arms at once: it is an explicit interaction by itself.
- **Pause.** When the subject changes, also from none to one, nothing answers for 500 ms: presentation asks before it sends an answer, and drops the key or the click while the pause lasts. While there is a subject the panel stays armed and key through the pause, so a second press of the same key is dropped instead of reaching the app in front, and keys that do not answer, such as `Tab` and `esc`, keep working. After the pause answers resume by themselves; the pointer does not arm again.
- **Disarming.** The pointer leaves the region, moving or dragging, or releases a button outside it; or the panel that takes keys closes. The panel then gives the keyboard back to the window that had it.
- **Losing the keyboard.** When key status goes to another window without the panel giving it away, because the user switched app or Space, the engagement is dropped until the next entry or click. The panel asks for the keyboard once, when it arms, and never again because the pointer moved.
- **One press, one answer.** Repeats of a held key are dropped.
- The panel becomes key without activating the app, because it is a `.nonactivatingPanel`, and it never becomes main.
- The rule for the mouse, entering, leaving, the dwell, arming and the pause is a pure value type in the platform layer, `PointerEngagement`, with tests. Every event carries its instant, so the value type holds the two durations and no clock. The platform layer is told a region, whether that region can take keys and its subject. It knows nothing about requests.

## Consequences

- Typing elsewhere is never interrupted by a panel that opens, and a click under a panel that just opened goes where it was aimed.
- Once armed, and while the pointer stays inside the panel, every keystroke goes to Blossom and not to the app in front. Leaving gives the keyboard back. During the dwell the keyboard is still with the app in front.
- A brush of the pointer over the panel no longer arms it, and a double press or a double click answers one request, not two.
- The pause does not cover the last request. Answering it leaves nothing pending, so the panel disarms and gives the keyboard back at once, and the second press of a doubled key reaches the app in front, as it did before the pause existed.
- The panel wakes itself once per dwell to arm, with a task that sleeps until the instant the value type names. The wake reports where the pointer is, so keys never arm for a pointer that left without an event, and a wake that comes early or late changes nothing: the value type decides from the instant it is given.
- The two durations come from the theme, as motion tokens, through the composition root. Why 400 and 500 is in [../design/tokens.md](../design/tokens.md).
- The region is a rectangle. The corners the shape rounds off belong to it, and while the window takes the mouse it takes it on its whole canvas; a click lands where the pointer is, which is inside the region.
- The pointer is watched with monitors for movement, drags and button releases, one global and one local, only while there is a region to watch, which is as long as the ear or a panel is drawn. They need no permission.
- Being key is not trusted alone. The panel drops any key event that arrives while it is not armed, and hands key status back at once if the system gives it unasked. A key event posted straight to the process reaches the last key window even after it resigned.
- `resignKey()` is called directly to give the keyboard back. AppKit's documentation says not to call it. It is called anyway because, for a non-activating panel in an app that is not active, nothing else returns the keyboard without hiding the window, and it does return it: a second window that logs its key status lost it when the pointer entered the panel, got it back when the pointer left, lost it on the next entry and got it back when the request was answered.
- Rejected: a global key monitor, which needs the Accessibility permission and sees every keystroke the user types anywhere.
- Rejected: activating the app on hover, which takes the menu bar and the active window away from the app in front.
- Rejected: taking the keyboard when the panel opens, which is exactly what [focus.md](focus.md) forbids.
- Rejected: arming as soon as the pointer enters, which this decision first did. Crossing the panel armed keys that can approve.
- Rejected: disarming during the pause. The keyboard would go back to the app in front for half a second, the second press of a doubled key would be typed there, and `Tab` and `esc` would stop for no reason.
