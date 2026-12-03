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

Four groups, with rows 38 tall: the label on the left, the control on the right. When they are taller than the window they scroll under the title.

| Group | Row | Control | Default |
|---|---|---|---|
| Notch | Open Blossom at login | switch | off |
| | Show on | segmented: Built-in display, Main display | Built-in display |
| | Hide in full screen apps | switch | on |
| | Hide over apps that fill the screen | switch, off while the row above is off | off |
| | Hide until something needs you | switch | off |
| Appearance | Theme | segmented: System, Light, Dark | System |
| | Accent | four swatches | Bloom |
| Feedback | Play a sound when an agent | three toggle buttons: needs you, fails, is done | needs you and fails |
| | Done for work of at least | segmented: Any, 30 sec, 1 min, 2 min, 5 min | Any |
| | Trackpad tap on alerts, peek and approvals | switch | on |
| Plan limits | Warn when a plan limit passes | segmented: Off, 50%, 75%, 90%, 95% | Off |
| | Start command lines to read limits | switch | off |

Plan limits ends with a note in tertiary: Codex limits come from its own logs; Claude Code keeps none, so with the switch on Blossom starts the user's `claude`, which asks Anthropic with the user's account through a request its authors mark as experimental. See [../roadmap/limits.md](../roadmap/limits.md).

Appearance opens with a preview of the notch drawn by its own views: a panel with two agents that are done in its ear and a selected row with the accent ring, under a band in the window's theme.

A label may carry a short clarification after a middle dot, in tertiary. The selected swatch is 20 points with a 2 point ring in the text color; the others are 16. A pressed toggle button has a 1.5 point accent border.

## Agents

The title, the sentence "Blossom launches every agent that is on and listens to what it reports.", and a primary button "Add agent" with a plus at the trailing edge of the header. Then one container with a row per agent, 50 tall:

- the tile at 24, with the agent's logo;
- the name at row title size, and below it in caption size, tertiary: "Included with Blossom" for an adapter that ships with Blossom, or, for one the user added, its command in Geist Mono;
- its status: the number of sessions or "Idle" in secondary, "Off" in tertiary, a "Stopped" state chip in red, or "Updating" in secondary while Blossom connects or disconnects it;
- when it is off: "Remove" for an adapter the user added;
- a switch.

After the configured agents come the agents Blossom includes an adapter for that are found on the Mac and not connected: the tile at half strength, the name in secondary, "Included with Blossom", "Off", and a switch that is off. Turning it on connects the agent, see [../decisions/connecting.md](../decisions/connecting.md). One whose hooks are still in its file says so in its inset block, "Its hooks are still in the tool, though Blossom does not start its adapter. Disconnect takes them out.", with "Disconnect". GitHub Actions has such a row when `gh` is found: turning it on asks `gh` for the repositories of the user and lists them in the inset block, each with a checkbox, with "Cancel" and "Watch"; Watch connects the adapter with the checked ones.

An agent says more in an inset block inside its own row, with a faint fill: one sentence and at most one action. One block at a time, the first that applies:

1. Stopped: why, and "Start again".
1. Off, for an adapter included with Blossom: "It is off, so Blossom does not start it, and its hooks stay in the tool and post nothing. Disconnect takes them out.", or for one without hooks "It is off, so Blossom does not start it. Disconnect takes it out of this list.", and "Disconnect". Turning the switch off only stops the adapter; Disconnect also takes Blossom's hooks out of the tool. The button is a control of its own, reached with the keyboard and named "Disconnect" and the agent for VoiceOver.
2. Its file was left alone: why in one sentence, and "Try again" on a connected agent. On an agent that is not connected the sentence comes alone: the file may have been left alone on the way out, so the way to connect it again is its switch.
3. Its hooks need repair: "Its hooks are not in place, so its sessions do not reach Blossom.", "Some of its hooks are missing." or "Its hooks are not the ones this Blossom installs.", and "Repair".
4. While it is on and Idle, what the agent needs that Blossom cannot do: that Claude Code and Gemini CLI run hooks only in folders the user trusted, that Codex runs them once trusted in `/hooks`, or that the Cursor CLI may read hooks only from a project. No action.

Besides that block, an agent whose adapter declares that it can act on sessions has one more inset block per agent of that adapter that declares it, after the first: "Let Blossom act on the sessions of <agent>" at body size, under it at caption size in secondary "Blossom sends what you type in the notch to <agent>, and can stop its turn. <agent> still asks you before what it asked before.", and a switch at the trailing edge, off by default. VoiceOver reads the switch by the first sentence. It shows only while the adapter runs, since an adapter declares what it can do when it starts; the choice is kept while it does not. See [../decisions/acting.md](../decisions/acting.md).

An agent that is off shows its tile at half strength.

Footer: the tertiary sentence "An agent is any program that speaks the adapter protocol." and the links "Write your own" and "Edit the configuration file".

"Add agent" opens a row under the list with one field for the command of an adapter and its arguments, in Geist Mono, and "Cancel" and "Add". Blossom downloads nothing for it.

## Shortcuts

One group with the only shortcut the user can change, "Open the command bar", shown as keycaps that record a new one when clicked. Default: `⌥ Space`.

A second group lists the request keys from [panels.md](panels.md) with the note that they are fixed and work only after a hover or a click.

## About

The app icon, the name, the version and "Open source, MIT". A secondary button "Check for Updates…", a switch "Check for updates automatically" that is off by default, and links to GitHub, the licenses and the adapter protocol.

A group Diagnostics shows, in Geist Mono and selectable, the exact text the secondary button "Copy Diagnostics" puts on the clipboard, and says "Copied" once it did, which VoiceOver also announces. The text holds the version, the commit and the identity of the build, the version of macOS, the model of the Mac, and the state of each adapter and plugin; never a path, a project, a session or what an agent did. Nothing is sent: the note under it says so. The licenses link opens `documentation/licenses.md` of the repository.
