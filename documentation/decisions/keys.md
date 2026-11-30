# Keys reach the notch only while the pointer armed it

**Status:** accepted

## Context

[focus.md](focus.md) says the notch never takes keyboard focus by itself, and the first panel obeyed by never being able to become key. The request panel is answered with single keys: a letter, `Tab`, `esc`. A window that can never be key receives none of them, and a window that takes them on its own lets a keystroke meant for another app approve a request. The same holds for the mouse: a panel that opens under the pointer must not catch a click that was meant for the app below.

## Decision

The notch panel may become key only while it is armed, and it arms only after an explicit interaction.

- **Region.** Presentation reports the bounding rectangle of the visible shape while something can be answered, and whether a panel that takes keys is open. With nothing to answer there is no region: the window ignores the mouse everywhere and watches nothing.
- **Mouse.** The window takes the mouse only while the pointer is inside the region and has moved there. A region that appears or grows under a resting pointer keeps ignoring the mouse until the pointer moves, so a click on its way to the app below still reaches it. A region that changes under an engaged pointer keeps the mouse.
- **Arming.** The pointer enters the region from outside, or a click lands inside it. Entering means real movement from outside to inside; the top edge of the screen counts as inside. Movement inside a region that appeared under the pointer arms nothing: the user clicks, or leaves and enters again.
- **Disarming.** The pointer leaves the region, moving or dragging, or releases a button outside it; the panel that takes keys closes; or nothing is pending. The panel then gives the keyboard back to the window that had it.
- **Losing the keyboard.** When key status goes to another window without the panel giving it away, because the user switched app or Space, the engagement is dropped until the next entry or click. The panel asks for the keyboard once, when it arms, and never again because the pointer moved.
- **One press, one answer.** Repeats of a held key are dropped.
- The panel becomes key without activating the app, because it is a `.nonactivatingPanel`, and it never becomes main.
- The rule for the mouse, entering, leaving and arming is a pure value type in the platform layer, `PointerEngagement`, with tests. The platform layer is told a region and whether that region can take keys. It knows nothing about requests.

## Consequences

- Typing elsewhere is never interrupted by a panel that opens, and a click under a panel that just opened goes where it was aimed.
- While the pointer is inside the panel after entering, every keystroke goes to Blossom and not to the app in front. Leaving gives the keyboard back.
- The region is a rectangle. The corners the shape rounds off belong to it, and while the window takes the mouse it takes it on its whole canvas; a click lands where the pointer is, which is inside the region.
- The pointer is watched with monitors for movement, drags and button releases, one global and one local, only while there is a region to watch. They need no permission.
- Being key is not trusted alone. The panel drops any key event that arrives while it is not armed, and hands key status back at once if the system gives it unasked. A key event posted straight to the process reaches the last key window even after it resigned.
- `resignKey()` is called directly to give the keyboard back. AppKit's documentation says not to call it. It is called anyway because, for a non-activating panel in an app that is not active, nothing else returns the keyboard without hiding the window, and it does return it: a second window that logs its key status lost it when the pointer entered the panel, got it back when the pointer left, lost it on the next entry and got it back when the request was answered.
- Rejected: a global key monitor, which needs the Accessibility permission and sees every keystroke the user types anywhere.
- Rejected: activating the app on hover, which takes the menu bar and the active window away from the app in front.
- Rejected: taking the keyboard when the panel opens, which is exactly what [focus.md](focus.md) forbids.
