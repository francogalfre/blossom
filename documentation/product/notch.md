# The notch

How Blossom behaves. This is the product specification; visual rules are in [design.md](design.md).

## Modes

| Mode | What the user sees | Status |
|---|---|---|
| `hidden` | Nothing, not even the ear. | not built |
| `idle` | The hardware notch, plus the ear when agents are running. | built, see below |
| `live` | Ongoing activity of a session shown in the notch. | not specified |
| `toast` | A short message that appears and leaves by itself. | not specified |
| `panel` | A surface below the notch, in three forms: peek, request and detail. | not specified |
| `command` | A command bar. | not specified |

A mode marked "not specified" needs a specification from the owner before anyone builds it. Do not invent its behavior.

## Idle

- **Nothing running.** The notch looks exactly like the hardware. On a Mac with a notch Blossom is invisible.
- **Agents running.** One ear grows to the right of the notch. There is never an ear on the left.
- **Tiles.** The ear shows one tile per agent that has at least one session, in the order the agents were announced. Three tiles at most; the rest collapse into `+N`.
- **Tile content.** The agent's logo. Without a logo, its initials on its identity colors. Logos are not part of the protocol yet, so every tile shows initials.
- **Badge.** One small badge shows the most urgent state among everything tracked: amber when an agent needs you, red when one failed, green when one is done. No badge when everything is simply working.
- **Order of urgency.** Needs you, then failed, then done.

Built so far: the ear, its tiles, `+N`, the badge, and following the screen when displays change. Not built: logos.

## Screens

- Blossom lives on the built-in display when it has a notch.
- On a screen without a notch it draws a virtual notch centered at the top, so the behavior is the same everywhere.
- The notch is measured, never assumed: `NSScreen.safeAreaInsets` gives its height and the auxiliary top areas give its width.
- The notch is measured again whenever the screen configuration changes: a display connected or removed, a resolution change, the lid closing. The panel moves without a restart.

## Focus

A panel that opens by itself never takes keyboard focus. The user is typing somewhere else, and a stolen keystroke could approve something.

- The window is an `NSPanel` with `.nonactivatingPanel` that cannot become key or main.
- Single-letter shortcuts work only after an explicit interaction: a hover, a click or a global shortcut.
- Nothing destructive or irreversible is one accidental keystroke away.

## Requests

An agent may stop and ask. There are two kinds.

- **Permission.** The agent wants to do something it may not do on its own. The user picks one of the options the agent offers.
- **Question.** The agent needs information only the user has.

A pending request raises the badge to amber. Answering happens in the request panel, which is not built: today the core records a permission request and never answers it.
