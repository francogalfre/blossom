# Settings

The one window of Blossom: 880 by 560, radius 12, in the light or dark window colors of [tokens.md](tokens.md).

## Sidebar

208 wide, in the sidebar color, with a border on its trailing edge.

- The mark at 18 in the accent and "Blossom" at title size.
- A tertiary caption, "Preferences".
- Items 28 tall with radius 6: a 14 point icon and a label at body size. General, Agents with the number of agents at its trailing edge, Shortcuts.
- Pinned to the bottom: About, with the version at its trailing edge.
- The selected item has the selected fill and medium weight.

## Pane

22 top, 28 sides, 18 bottom. A window title, optionally one secondary sentence, then groups.

A group is a tertiary caption above a container: a border, radius 10, rows separated by a row separator. Never one card per setting.

## General

Three groups, with rows 38 tall: the label on the left, the control on the right.

| Group | Row | Control | Default |
|---|---|---|---|
| Notch | Open Blossom at login | switch | off |
| | Show on | segmented: Built-in display, Main display | Built-in display |
| | Hide in full screen apps | switch | on |
| | Hide until something needs you | switch | off |
| Appearance | Theme | segmented: System, Light, Dark | System |
| | Accent | four swatches | Bloom |
| Feedback | Play a sound when an agent | three toggle buttons: needs you, fails, is done | needs you and fails |
| | Trackpad tap when a panel opens or you approve | switch | on |

A label may carry a short clarification after a middle dot, in tertiary. The selected swatch is 20 points with a 2 point ring in the text color; the others are 16. A pressed toggle button has a 1.5 point accent border.

## Agents

The title, one sentence, and a primary button "Add agent" at the trailing edge of the header. Then one container with a row per agent, 50 tall:

- the tile at 24;
- the name at row title size and its command below, in Geist Mono at caption size, tertiary;
- its status: the number of sessions or "Idle" in secondary, "Off" in tertiary, or a "Stopped" state chip in red;
- a switch.

A stopped agent expands inside its own row: an inset block with a faint fill that says why in one sentence and offers one action. An agent that is off shows its tile at half strength.

Footer: one tertiary sentence on what an agent is, and the links "Write your own" and "Edit the configuration file".

## Shortcuts

One group with the only shortcut the user can change, "Open the command bar", shown as keycaps that record a new one when clicked. Default: `⌥ Space`.

A second group lists the request keys from [panels.md](panels.md) with the note that they are fixed and work only after a hover or a click.

## About

The app icon, the name, the version and "Open source, MIT". A secondary button "Check for Updates…", a switch "Check for updates automatically" that is off by default, and links to GitHub, the licenses and the adapter protocol. The licenses link opens `documentation/licenses.md` of the repository.
