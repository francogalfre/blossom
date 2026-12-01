# The notch

How Blossom behaves. This is the product specification. The rules that always hold are in [design.md](design.md), and how each mode looks is in [../design/](../design/README.md).

## Modes

| Mode | What the user sees | Status |
|---|---|---|
| `hidden` | Nothing, not even the ear. | built, see Hidden; not tried by hand with a real full screen app |
| `idle` | The hardware notch, plus the ear when agents are running. | built, see below |
| `live` | Ongoing activity of a session shown in the notch. | built, see Live |
| `toast` | A short message that appears and leaves by itself. | built, see Toast |
| `panel` | A surface below the notch, in three forms: peek, request and detail. The context menu of the ear is a fourth one, the panel of a plugin a fifth, and the introduction of first launch a sixth. | built, see Requests, Peek and Detail; detail shows the header, the context, the steps and the output of a session, or the stages of a run |
| `command` | A command bar. | built, see Command; what needs a real keyboard is not tried by hand |

Every mode is specified below. Build what is written; where something is missing, ask the maintainer instead of inventing it.

## Changing mode

| From | To | When |
|---|---|---|
| idle | live | Exactly one session is working. With several, the ear keeps the stack. |
| any | toast | A session finishes, fails or needs you. One toast at a time, in order. |
| toast | idle or live | After four seconds. |
| any | request | A request arrives. At once and by itself: no toast comes first. Under peek, detail, the context menu or the panel of a plugin it waits until that one closes. |
| idle, live, peek or request | context menu | The user right-clicks the notch. From a request, closing the menu gives the request back. |
| idle or live | peek | The pointer rests on the ear. |
| peek | detail | The user opens a session row. |
| idle, live or peek | plugin panel | The user opens it, from its indicator in peek or from the command bar; or a command the user picked answers with it while nothing else is open. |
| detail | peek | The user goes back, or the session of the detail leaves. |
| any | command | The global shortcut. |
| any | hidden | The user turned on "Hide until something needs you", or a full screen app is in front and "Hide in full screen apps" is on. |

The core applies this table: the mode is a projection of the notch state, see [../decisions/modes.md](../decisions/modes.md). A mode that is decided and not drawn yet shows the ear. A line marked *built choice* says what the core does where the table is silent; they are listed in [../roadmap/README.md](../roadmap/README.md#provisional-decisions) under "Provisional decisions".

- **One mode at a time.** An open panel comes first, then hidden, then the first toast that waits, then live, then idle. *Built choice:* a toast waits while a panel is open and is shown when it closes.
- **Toasts in order.** A session that completes, fails or starts to wait raises one. A status that is reported twice raises one toast. *Built choice:* a toast that stopped being true before its turn is dropped: its session left or changed status.
- **A request.** It becomes the request panel at once, without a toast of its own: the panel opens by itself, as Requests says. This is decided, see [../decisions/opening.md](../decisions/opening.md). *Built choice:* a session that waits and also has a pending request raises no toast, so one thing is said once.
- **A session that waits without a request.** It has no request to become, so its toast leaves like the others and the badge stays amber. *Built choice.*
- **Live.** Exactly one session is working, whatever the others are. *Built choice:* a session that is done or failed next to it does not keep the stack. *Built choice:* a session with a pending request is not working: it needs you.
- **Peek.** The pointer rests on the ear while the mode is idle or live. *Built choice:* with a request pending peek does not open: the pointer that reaches the ear opens the request panel, as Later says. Peek closes once the pointer is away, and when the last session leaves. *Built choice:* a request that arrives while peek or detail is open leaves it open, and its panel opens when that one closes.
- **Detail.** Opening the row of a session shows its detail. *Built choice:* a session with a pending request shows that request instead. *Built choice:* detail closes once the pointer is away, like peek, and falls back to peek when its session leaves.
- **Hidden.** While the notch is concealed, the ear, toasts and panels are gone. A session that needs you or fails ends it; one that completes does not. *Built choice:* a toast that waited when the notch became concealed is dropped, not kept for later. *Built choice:* hidden draws nothing at all, so on a screen without a notch the virtual notch goes too: a black shape over a full screen video is what hiding is for. When hiding ends the shape is back at once and grows from the notch; when it starts the shape fades while the ear shrinks.
- **Command.** The global shortcut opens the command bar from any mode and closes it, see Command. *Built choice:* it comes before everything else, a panel and hidden included.

## Idle

- **Nothing running.** The notch looks exactly like the hardware. On a Mac with a notch Blossom is invisible.
- **Agents running.** One ear grows to the right of the notch. There is never an ear on the left.
- **Tiles.** The ear shows one tile per agent that has at least one session, in the order the agents were announced. Three tiles at most; the rest collapse into `+N`.
- **Tile content.** The agent's logo, as a one-color mark on its identity color. Without a logo, its initials. A tile draws the logo its adapter sends, or the one it names from the catalog Blossom ships. A name the catalog does not have shows initials.
- **Badge.** One small badge shows the most urgent state among everything tracked: amber when an agent needs you, red when one failed, green when one is done. No badge when everything is simply working.
- **Order of urgency.** Needs you, then failed, then done.

Built so far: the ear, its tiles with their logo, `+N`, the badge, and following the screen when displays change.

## Live

One session is promoted: the notch grows to both sides, inside the menu bar, with the agent on one side and what it is doing and for how long on the other. When the agent reports a measurable step, its progress replaces the clock.

Built. Its look is in [../design/notch.md](../design/notch.md), and when it appears is under Changing mode.

- **What it says.** What the adapter reported the session is doing. *Built choice:* without an activity, the title of the session; without either, only the tile and the time.
- **Time and progress.** The time counts from the moment the status became working. A reported progress replaces it, as two numbers and a ring, until the next activity or status. *Built choice:* an activity is forgotten when the status changes or the adapter withdraws it with a blank one, and a progress that cannot be, a total of zero or more done than the total, is not shown.
- **A run.** *Built choice:* a single working run, a session with stages, shows the name of its current stage in place of the activity, and its position, `2 of 4`, in place of the time.
- **A session not yet prompted.** A session appears when it starts working, not when it opens. The Claude Code adapter starts a session with its first event that gives it a status or raises a request, so a `claude` that was just opened and waits for its first prompt is not in the notch, and is never promoted.
- **The badge.** *Built choice:* live keeps the badge of the ear after the time, so a session that failed or is done next to the working one is not hidden.
- **Width.** Both sides are as wide as the wider one needs, and no wider than a third of the space beside the notch. *Built choice:* nor wider than the window Blossom draws in allows, 265 points a side beside a notch of 190.
- **The pointer.** Resting on live opens peek, as on the ear. *Built choice:* the whole shape counts, the notch included, because the tile sits on its other side. Peek is narrower than a wide live, and the pointer that opened it from the far end of live has not left: peek stays open while it stays there, and closes 300 ms after it moves off without entering peek.
- **Peek.** A working row shows the progress of its session in place of its time when there is one, and the arc of its status icon shows how far it is.
- **Claude Code.** Its adapter reports the tool in use as the activity, by the name Claude Code gives it, such as `Bash` or `Edit`, and withdraws it when the tool ends, when its batch ends without it having run, as after a permission rejected in Blossom, or with the next prompt; a tool without a name withdraws the one before. Between tools live shows the folder of the session. *Not checked:* whether a rejection in the terminal that interrupts the turn ends the batch; if it does not, the name stays until the next prompt or until Claude Code says it is idle. *Built choice:* only the tools of the session itself, not the ones its subagents use, and no progress. A tool that takes an instant, such as reading a file, shows its name for an instant: live may flicker between the folder and the names of quick tools, and each change may resize it. That is not tried by hand with a real session, and whether it is acceptable is the maintainer's to judge.

## Toast

The notch drops one message, holds it for four seconds and takes it back. It never takes focus. A request does not wait behind a toast: its panel opens by itself, see Requests. The toast for "needs you" is left for a session that waits without a request, and it leaves like the others. *Built choice.*

Built. The app holds a toast for the four seconds and reports it; the core takes it back, see [../decisions/modes.md](../decisions/modes.md). *Built choice:* the four seconds count from the moment the toast starts to grow. *Built choice:* a toast for a session that is done is not shown again once a panel interrupts it, however briefly it was up. One for a failure or for a session that waits is held again, for its whole time, when the panel closes: a failure is never lost behind a request. *Built choice:* a toast takes neither the mouse nor the keys: while it is shown the window has no interactive region, so a click on it reaches the app below.

- **What it says.** *Built choice:* the title names the agent and what happened, "Aurora Code is done", "Aurora Code failed" or "Aurora Code needs you". The second line is the reason the adapter gave with the status, which for a session that waits is what the agent wants; without one, the title of the session; without either, a sentence: "It is your turn", "It stopped on an error" or "It is waiting for you". A run that is done says "The run finished" in place of "It is your turn", and a run that failed at a stage names it, "Stopped at Package", in place of its reason or its title.
- **VoiceOver.** *Built choice:* a toast takes neither focus nor the pointer, so VoiceOver never lands on it. It is announced when it appears, its title and its second line as one sentence, "Aurora Code is done. It is your turn".
- **Cue.** A toast plays the sound of its kind and a trackpad tap, each only while its preference is on. *Built choice:* the cue plays when the toast is raised, also when the toast has to wait behind a panel. *Built choice:* a request that can be shown plays the cue of "needs you" when it arrives, although it raises no toast. *Built choice:* several things in a row play once. A cue is held from the moment it is raised until two seconds after the app played it, and while it is held another one plays only if the user would otherwise miss a sound: it has a sound that is turned on, and the held one has none or is less urgent, needs you over failed over done. With the sounds as they come, three sessions that complete together play once, a completion right after a failure plays nothing, a failure right after a completion plays over it, and a failure right after a request plays nothing, also when its toast shows later. A session that waits and asks at once plays once for the same reason. Once the hold is over anything plays again, however long a panel stays open. When two cues are raised before the app plays the first, only the second is played, and by this rule it is the one that mattered more. *Built choice:* what raises no toast plays nothing, such as a session that completes while the notch is concealed. *Built choice:* the tap is the same for every kind, and the sounds are the system's: Tink for needs you, Basso for failed, Pop for done. *Built choice:* approving a request, with an option that allows once or always, plays the tap alone, with no sound, and rejecting plays nothing. That tap is feedback for what the user just did. It is counted apart from the cues, so no hold delays it and it never takes the place of a sound the app has not played yet. The trackpad taps only under a finger, so an approval by key, with the hands on the keyboard, is probably not felt; this is not tried by hand.

## Sessions

- **Working.** The agent is doing something. No badge.
- **Done.** The agent finished what it was asked and it is the user's turn. For an agent that works in turns, the end of each turn is done. A new prompt makes the session working again.
- **Needs you.** The agent stopped to ask: a permission, a question, or anything it cannot continue without.
- **Failed.** The agent stopped on an error.

A session appears when its agent starts working, not when it opens.

A session that is done or failed stays in the ear, with its badge, until the user dismisses it. Dismissing is available from the context menu, the command bar and the detail panel. Built: from the detail panel, one session at a time, and from the context menu, all at once. The command bar dismisses them all too. A dismissed session comes back if it starts working again, if it starts waiting for the user, or if it raises a request. *Built choice:* the core remembers the hundred sessions dismissed last; one dismissed before them is forgotten and does not come back. *Built choice:* one that only completes or fails again stays dismissed: the user already put it away as finished. While it is dismissed the notch keeps the status and the title it reports and shows none of it, so a session that comes back because it asks has the status it last reported, and it stays after that request is gone, like any session. Dismissing never cancels a request: a request ends when the user answers it, when the agent withdraws it or when its session closes, so a session that is done or failed and still has a pending request stays, from the context menu as from the detail panel, until that request is answered or withdrawn. *Built choice:* that holds also for a request the notch cannot show, see the known gaps of the roadmap.

A session the user closes in the agent's own interface leaves the ear at once: there is nothing left to act on.

Built so far, in the core: a session that waits for the user without a request counts as needs you and is not dismissed with the finished ones; a closed session leaves at once and its pending requests are cancelled.

## Subagents

An agent may start helpers of its own. A subagent is never a session and never a tile. It belongs to the session that started it:

- while a subagent works, its session is working;
- a request from a subagent is a request of its session, and says which subagent asks;
- peek shows how many subagents a session is running.

## Pipelines

A CI/CD run is a session with stages. Its service has a tile in the same stack as the agents. A run is working, done or failed like any session, and its stage shows where it is. It needs you only when it waits for an approval. Blossom shows pipelines and does not drive them: re-running or cancelling happens in the service.

## Plugins

A plugin may add an indicator at the foot of peek, commands in the command bar, and a panel opened from either. It never appears in the ear and never does anything by itself: no toast, no panel, no sound. What it may reach on the machine is granted by the user, per plugin.

- **The panel of a plugin.** Built as a form of the panel, see [../architecture/plugins.md](../architecture/plugins.md). *Built choice:* it opens over nothing or over peek, and never over a request, detail, the context menu, the command bar or first launch. *Built choice:* the panel a command answers with opens only where nothing else is open, or over the panel of its own plugin, and then it takes no key until the pointer arms it. *Built choice:* it closes with `esc`, when the pointer leaves it as it leaves peek, and with the command bar. *Built choice:* a request that arrives while it is open waits, as under peek.

## Hidden

A setting, off by default. While hidden, Blossom draws nothing even with agents working. A session that needs you or fails brings the ear back; one that completes does not.

In a full screen app Blossom hides with the menu bar and follows the same rule. That setting is on by default.

Built. The app tells the core when a full screen app comes to the front or leaves it, and the core decides, see [../decisions/modes.md](../decisions/modes.md).

- **What counts as in front.** *Built choice:* the app that is active presents itself in native full screen, as the system reports it. An app that only hides the menu bar, such as a game with its own full screen, does not count.
- **Two displays.** *Built choice:* the rule follows the active app, not the display of the notch. The notch hides while the active app is in full screen on the other display, and it stays while a full screen app sits on its own display and the user works in another app elsewhere.
- **The menu bar that comes down.** *Built choice:* while the full screen app stays active the notch stays hidden, also when the pointer brings the menu bar down. Only a session that needs you or fails brings it back.

None of this is tried by hand with a real full screen app. It rests on the presentation options the system documents. To check by hand, with `bun run dev` and an app in native full screen: the ear is gone while that app is active and back when another app or the desktop is; a request still opens its panel there; swiping between two full screen Spaces does not flash the ear.

## Peek

Opens when the pointer rests on the ear, after a short delay so it does not trigger on the way to the menu bar. It lists every session grouped by agent. It closes shortly after the pointer leaves.

Built. Its look is in [../design/panels.md](../design/panels.md), and when it opens and closes is under Changing mode.

- **Resting.** The pointer entered the ear from outside and stayed for 150 ms. The ear is the part to the right of the notch: a pointer parked under the notch itself opens nothing. A pointer that crosses the ear does not open it, and neither does an ear that appears under a pointer that was already there. *Built choice:* a click on the ear rests like a hover, so it opens peek after the same delay. Peek closes 300 ms after the pointer left the panel; coming back sooner keeps it open. *Built choice:* a pointer that was inside when the panel changed into a smaller one has not left while it stays where it was, see [../decisions/keys.md](../decisions/keys.md).
- **Rows.** Agents in the order they were announced, and under each its sessions in the order they started. A row shows the title of the session, or "Untitled session" until its adapter names it, followed in secondary by its branch when the adapter sent one.
- **Trailing value.** *Built choice:* a working session shows how long it has been working, counting up; a working run shows its current stage and its position instead, `Test · 3 of 4`; one that needs you, failed or is done shows the chip of its state.
- **Second line.** A session that needs you or failed has one when there is something to say: what its pending request asks, or the reason its adapter gave. *Built choice:* without either it stays a row of one line. A run always has a second line: its stage bar, a segment per stage in the text color and never in a state color, followed for a failed run by the stage where it stopped, "Stopped at Package", in place of the reason, and for a run that needs you by what its request asks.
- **Keys.** Peek opens under a pointer that is resting, and Focus says that is not a hover: it takes no key until a click lands in it, or the pointer leaves and enters again and stays for the dwell. The ear it opened from already had the mouse, so a click or a right click there still lands on Blossom. So a pointer parked on the ear opens peek and never takes the keyboard, and the arrows answer only after a click inside peek, on its header or its footer if no row is to be opened, or after leaving and entering again. Once armed, `↓` and `↑` move a selection through the rows and stop at the ends; `↩` opens the selected row, and a click opens the row under the pointer. *Built choice:* nothing is selected until an arrow is pressed, except on the way back from detail, where the row of that session is selected, and an arrow that is held moves one row.
- **Time.** *Built choice:* the time of a working session counts from the moment its status became working, and keeps counting while one of its requests is pending.
- **Long lists.** *Built choice:* past 320 points the list scrolls inside the panel and follows the selection.
- **Subagents.** A working row shows how many subagents its session runs, as a neutral chip before its time or its progress, such as "2 subagents". *Built choice:* only while the session works and has no request, see [../decisions/subagents.md](../decisions/subagents.md).
- **Indicators.** Built: one chip per plugin with something to say at the foot of the list, see [../architecture/plugins.md](../architecture/plugins.md). *Built choice:* a click on a chip opens the panel of its plugin. *Built choice:* they are asked again once 60 seconds passed since they were asked, the next time the user opens peek.

## Detail

Opens from a session in peek. It shows that session: its status, its steps and its latest output. Steps and output need data the protocol does not carry yet; [../roadmap/detail.md](../roadmap/detail.md) specifies it.

Built as far as the data goes. Its look is in [../design/panels.md](../design/panels.md).

- **Header.** The tile of the agent, the title of the session, the agent and the state of the session, and for a working session how long it has been working. *Built choice:* a session that needs you, failed or is done shows no time, as in peek.
- **Reason.** *Built choice:* below the header, in secondary, what peek shows on the second line of the row: what a pending request of the session asks, or else the reason its adapter gave for a session that waits or failed. Up to six lines.
- **Back.** `←`, or a click on "All sessions" in the first strip, returns to peek. *Built choice:* the row of that session is the selected one there, so the arrows continue from it.
- **Dismiss.** `⌫`, or a click on dismiss in the footer, removes the session and returns to peek, or closes the panel when it was the last one. *Built choice:* it is offered only for a session that is done or failed and has no pending request, so dismissing never cancels a request; one that works, waits or asks cannot be dismissed. *Built choice:* it pauses like an answer: for 500 ms after detail opens neither the key nor the click dismisses, so a double click on a row or a doubled key does not. The session comes back when it starts working again or raises a request, as Sessions says: the core remembers a dismissed session, one of the hundred dismissed last, until its adapter closes it, or until that adapter is turned off, removed or started again.
- **Steps of a run.** The stages of a run are its steps, each with its status icon and its name; one that has not started shows a small dot and "waiting", one that was skipped "skipped". *Built choice:* the stage the run is at, or stopped at, is in primary and the others in secondary; past eight steps the list scrolls. The time of each stage is not built: see [../roadmap/pipelines.md](../roadmap/pipelines.md).
- **Open in the browser.** `↩`, or a click on open in the footer, opens the page of the session in its service, for a session whose adapter sent one, such as a run. *Built choice:* it pauses like dismiss, so the `↩` that opened detail, pressed twice, does not also open the browser.
- **Keys.** Detail opens with a click on a row or with `↩`, both explicit, so `←` answers at once and `⌫` and `↩` after the pause. *Built choice:* detail is shorter than most lists, so the row that was clicked is often below it. That pointer has not left: detail stays open while it stays where it was. It is outside what is drawn, though, so it has neither the mouse nor the keys there: a click goes to the app below, and `←`, `⌫` and `↩` answer once the pointer has moved into detail and stayed, or clicked in it. The same holds for `↩` on a selected row, and on the way back to a peek that lost a row.
- **A request that arrives.** *Built choice:* it waits while detail is open, as under peek. If it belongs to the session of the detail, the header says "Needs you", the reason is what it asks, and dismiss is not offered.
- **Context.** The labels the adapter sends, such as the folder and the branch, as neutral chips in Geist Mono under the header and the reason. A session without context draws no row for them. The branch of `session_info_update` is not drawn in detail: it is a label of the context when the adapter sends it there.
- **Steps of an agent.** The plan of its turn, each step with its status icon, what it is and its time: counting while it is in progress and the session works, how long it took once finished, nothing while pending or when the adapter sent it finished. The step in progress is primary and the others secondary. *Built choice:* a pending step has no icon, since the dot and "waiting" belong to the stages of a run, and past four steps the list scrolls and opens with the step in progress in view.
- **Output.** The latest lines the session printed in its turn, in a code block in Geist Mono, the newest in primary, each line cut at its end and never wrapped. *Built choice:* past four lines the block scrolls, opened at the newest. A new turn empties the steps and the output, and keeps the context.

## Command

A command bar opened with a global shortcut, `⌥ Space` by default. It is the one shortcut the user can change. Because the user asked for it, it may take the keyboard. Pending requests come first in its results.

Built: what the bar lists, in which order, and what running a result does, in the core, and the bar that draws it and takes the keyboard. Its look is in [../design/panels.md](../design/panels.md). The shortcut is registered with the system, see [../decisions/registration.md](../decisions/registration.md).

- **The shortcut.** Registered with a call that asks for no permission and shows no dialog, so it works from any app and from a full screen app. Changing it in settings takes effect at once. *Built choice:* a shortcut another app holds as a hot key shows a note in the Shortcuts pane: one that was stored and is taken at launch, and one that is recorded, which is then not stored. The second is reasoned and not tried by hand: the other app probably takes the press before Blossom can record it. *Built choice:* while a shortcut is being recorded the shortcut is off, so pressing it records it. *Built choice:* a shortcut without `⌘`, `⌃` or `⌥`, which only a hand-edited file can hold, is not registered.
- **Opening.** The shortcut opens it from any mode, and closes it while it is open. *Built choice:* it takes the place of any panel, and a request panel it replaces is put off, as with later; that request is listed under "Waiting for you". *Built choice:* it opens while the notch is concealed too, by the setting or behind a full screen app, because the user asked for it.
- **Plugins.** *Built choice:* after "Waiting for you", one group per plugin that is loaded and on, named after it, with its commands and "Open its panel" for a plugin that has a panel; each result carries the tile of the plugin. Running a command closes the bar and asks the plugin; "Open its panel" opens the panel of the plugin in place of the bar, with the keyboard of the bar. See [../architecture/plugins.md](../architecture/plugins.md).
- **Results.** Three groups, in order, with the groups of the plugins after the first: "Waiting for you", the pending requests in the order they were raised; "Sessions", every session in the order of peek; "Blossom", dismiss finished sessions, settings, hide until something needs you, and quit. A group without results is not listed. *Built choice:* dismiss finished sessions is listed only while there is a finished session, with their number. Hide until something needs you says whether it is on.
- **Typing.** *Built choice:* a result is listed when every word typed appears in its words, whatever the case: the agent and what it asks for a request, the agent and the title for a session, the name of the plugin and the title of its command, or "open its panel", for a plugin, the name of the action for Blossom, and "preferences" too for settings.
- **Selection.** *Built choice:* nothing is selected until an arrow is pressed; the first arrow, whichever it is, selects the first result, and the selection stops at the ends, as in the context menu. Typing drops it, and so does a result that leaves.
- **Running.** The selected result runs with `↩`, and a click runs the result under the pointer. A request opens its request panel, as the user asked for it: the bar never answers it. A session opens its detail, or its request when it asks, as from peek. Dismiss, hide, settings and quit do what the context menu does and close the bar. *Built choice:* a result that the query does not list does nothing. The app runs a result, and opens settings or quits for one, only while the bar it last drew lists it. *Built choice:* a panel opened from the bar stays while the notch is concealed, and so does the panel the user moves to from it, such as peek after back from detail; once it closes, the notch is hidden again.
- **Closing.** `esc`, the shortcut again, or running a result. A request that arrives while the bar is open is listed in it and waits, and its panel opens by itself when the bar closes, as under peek.
- **The pointer.** *Built choice:* resting on the ear or moving away neither closes the bar nor opens peek, and a right click opens no menu over it.
- **The keyboard.** The bar takes the keyboard when it opens, with no hover and no click, because the user asked for it; Blossom does not become the active app, so the app in front keeps its menu bar and gets the keyboard back when the bar closes, in every way it closes. A panel the bar opens, a request or a detail, keeps the keyboard, and so does peek after back from that detail; the request still waits the pause of 500 ms before a key answers. Only that request answers keys without the pointer: the next one after an answer, the one `Tab` shows and one that takes its place by itself need a click or the pointer, see [../decisions/keys.md](../decisions/keys.md). The keyboard goes back when that panel closes. *Built choice:* a click anywhere outside Blossom, or the keyboard moving to another window, closes the bar, and gives up the keyboard of a panel it opened, which then waits for the pointer like any other.
- **Typing.** *Built choice:* a key that is held types once, as everywhere in the notch: its repeats are dropped. `⌘X`, `⌘C`, `⌘V` and `⌘A` work in the query, since Blossom has no Edit menu to give them.

## Context menu

Right-clicking the ear offers Settings, Dismiss finished sessions, Hide until something needs you, and Quit Blossom. With the command bar, it is the way into settings and out of the app from the notch: Blossom has no Dock icon and no menu bar item. The main menu offers both too, and it shows only while the settings window is open. Opening Blossom again while it runs, from Spotlight or Finder, opens the settings window: it is the way in when there is no ear to click. *Built choice:* reasoned from how macOS tells a running app that it was opened again, and not tried by hand on a running app.

Built. Its look is in [../design/notch.md](../design/notch.md).

- **Opening.** A right click, or a click with `⌃` held, on the ear, on live or on peek opens it. Peek opens 150 ms after the pointer stops on the ear, so the right click usually lands on peek, and the menu takes its place. It is one more form of panel for the core, which decides when it may open: while the mode is idle or live, or from peek. *Built choice:* not over a toast, detail or the introduction of a first launch. *Built choice:* it opens over a request panel too, so settings and quit stay within reach while an agent asks, and closing the menu gives the request back, without the keys. A request that was put off opens again when the pointer enters the ear, so the right click usually finds its panel there; where it finds the bare ear instead, the menu opens and leaves the request put off.
- **Closing.** Choosing an item closes it, and so do `esc` and the pointer once it is away. *Built choice:* a request that arrives while it is open waits, as under peek, and its panel opens when the menu closes.
- **Settings.** Opens the settings window, as `⌘,` does.
- **Dismiss finished sessions.** Sends the intent that removes every session that is done or failed and has no pending request, and shows how many those are. With none it is drawn at half strength and does nothing. They come back when they work again or raise a request, as Sessions says.
- **Hide until something needs you.** Changes the preference, the same one as the switch in settings. *Built choice:* a check at its trailing edge while it is on.
- **Quit Blossom.** Quits. *Built choice:* by a click or with `↩` on the selected item only. The design draws `⌘Q` next to it, and it is decided that `⌘Q` does not quit while the notch has the keyboard, so the key is neither drawn nor answered here.
- **Keys.** The right click is a click, so the keys of the menu answer at once when it lands on peek or a request where the menu then is, under the ear, and after the dwell when it lands on the bare ear or on live, which take no keys. A right click on a part of a wide panel that the menu does not cover leaves the pointer beside the menu: its keys answer once the pointer moves into it and stays, or clicks in it. `↓` and `↑` move a selection through the items that can be chosen and stop at the ends, `↩` chooses, `esc` closes. *Built choice:* nothing is selected until an arrow is pressed, and the first arrow, whichever it is, selects the first item: return never quits unless the selection was moved down to "Quit Blossom". *Built choice:* the selected item takes the raised fill and the accent border, like the selected row of peek; the item under the pointer takes the fill alone. *Built choice:* which item is selected is state of the view, unlike the selection of peek: the items are fixed and two of them act on the app, not on the notch.
- **Width.** *Built choice:* 240, the least that shows "Hide until something needs you" whole with its check; the design says at least 220. Beside a notch so wide that 240 would not fit in the window Blossom draws in, it is as wide as fits.
- **Hiding from the menu.** Once "Hide until something needs you" is on, the ear is gone and with it the menu, until a session needs you or fails. The ways back are the command bar, whose result for hiding turns it off while it is on, and the settings window, whose General pane has the same switch: opening Blossom again while it runs brings that window up. If Blossom was not running, the first time only starts it, hidden as it was left, and the second opens settings.
- **A request under the menu.** One that arrives while the menu is open waits, and its panel opens by itself when the menu closes, without the keys the menu had: the pointer has to click inside the panel, or enter it from outside and stay. It opens on the first request that arrived under the menu and is still pending, also when another one had been put off before; if none of them is left, nothing opens.

The settings window takes the keyboard, because the user opened it. Closing it gives the keyboard back to the app that had it.

## First launch

There is no onboarding window. Blossom introduces itself from the notch in three steps: what it is, which agents to turn on, and the shortcut, which the user learns by pressing it. Built as [../decisions/introduction.md](../decisions/introduction.md) says: the first time Blossom starts without a configuration, and never again; the steps are what it is, which agents there are, and opening at login, and the step about the shortcut waits for the command bar. It takes no key until a hover or a click, return continues, `esc` closes it for good at any step, and a request is shown over it. Sound and haptics are not asked; they keep their defaults. Opening at login is off until the user accepts it at first launch or turns it on in settings, see [../decisions/login.md](../decisions/login.md).

## Screens

- Blossom lives on the built-in display when it has a notch. A setting, "Show on", lets the user choose the main display instead. The main display is the one that holds the menu bar in the arrangement of the system's display settings. Without a display with a notch, Blossom lives on the main display whatever the setting says. Built: changing the setting moves the notch at once.
- On a screen without a notch it draws a virtual notch centered at the top, as tall as the menu bar, so the behavior is the same everywhere and nothing that stays as tall as the notch, the ear and live, reaches below the menu bar. The height is one point less than the gap the screen leaves above its visible area. *Built choice:* that point is an inference from one measurement: on a notched display the gap is 33 and the notch 32. Whether a display without a notch has the same extra point is not tried by hand; if it does not, the virtual notch is one point short, never tall. While the menu bar hides itself there is no gap, and the height is the thickness of the status bar of the system, 22: a little short when the bar comes down, never below it. It is measured when the displays change or the "Show on" preference does; a menu bar that starts or stops hiding keeps the height measured before until then.
- The notch is measured, never assumed: `NSScreen.safeAreaInsets` gives its height and the auxiliary top areas give its width.
- The notch is measured again whenever the screen configuration changes: a display connected or removed, a resolution change, the lid closing. The panel moves without a restart.

## Focus

A panel that opens by itself never takes keyboard focus. The user is typing somewhere else, and a stolen keystroke could approve something.

- The window is an `NSPanel` with `.nonactivatingPanel`. It never becomes main, and it becomes key only while armed, or while the command bar holds the keyboard; see [../decisions/keys.md](../decisions/keys.md).
- Single-letter shortcuts work only after an explicit interaction: a hover, a click or a global shortcut. A hover is the pointer entering the panel and staying inside it for a short dwell; a pointer that only crosses the panel on its way elsewhere arms nothing. A click inside the panel arms at once. All three are built: the global shortcut gives the command bar the keyboard.
- A panel that opens or grows under a resting pointer is not a hover. A request that opens that way takes no click until the pointer moves; peek keeps the mouse the ear already had. Neither takes a key until the user clicks inside it, or leaves and enters again.
- When the pointer leaves, the keys stop and the keyboard goes back to the window that had it. They also stop when the user moves the keyboard to another window, until the next entry or click.
- Nothing destructive or irreversible is one accidental keystroke away.

## Requests

An agent may stop and ask. There are two kinds.

- **Permission.** The agent wants to do something it may not do on its own. The user picks one of the options the agent offers.
- **Question.** The agent needs information only the user has. It asks one question and offers a few answers of its own, and the user picks one. There is no allow and no reject, and none of the answers is the safe one.

A pending request raises the badge to amber. The core answers a request when the user resolves it with one of its options: the agent continues, and the badge leaves amber once nothing is pending and no session waits for the user. A pending request also ends, and stops counting for the badge, when its session is closed, when the user answers it in the agent's own interface, or when its adapter goes away. In every case but the adapter that goes away the agent is told it was cancelled. Dismissing a session is not one of these cases: a session with a pending request cannot be dismissed. The user chooses in the request panel.

### The request panel

Built for permission requests. A question is shown in the same panel, specified under "Questions" below and in [../roadmap/questions.md](../roadmap/questions.md). Its look is in [../design/panels.md](../design/panels.md). A line marked *built choice* says what the app does today where the maintainer has not decided; the questions are listed in [../roadmap/README.md](../roadmap/README.md).

- **Opening.** It opens by itself when a request arrives, also when an earlier one was put off with later. It never takes the keyboard by itself. No toast comes first: see [../decisions/opening.md](../decisions/opening.md).
- **VoiceOver.** *Built choice:* the panel opens without taking focus, so each request it shows is announced when it appears: who asks, from which adapter, and what, "Aurora Code needs permission. From adapter 1 in Agents settings, “Mock”. bun run test". That covers the next request after an answer, the one `Tab` shows, and the panel shown again after later, the context menu or hiding. The description is said whole, however long.
- **Which adapter asks.** An adapter names itself and its agents and gives them their colors and their logo, so one adapter can give its agent, or itself, the identity of another's. The panel says which adapter each request comes from, first by the place of its row in the Agents pane, which only the user orders and no adapter can write, then by the name the adapter gave itself, in quotes: "From adapter 2 in Agents settings, “Codex”". *Built choice:* an agent is a look-alike when it shares with an agent of another adapter its name read loosely, its logo, or two colors that differ by less than 32 in every channel, or when its adapter is named like another adapter; both are look-alikes, whichever started first. Each request of a look-alike carries a "Look-alike" chip and says "An agent of another adapter looks the same." Nothing is taken from either agent, neither its logo nor its colors. A name is read loosely: case, spaces, punctuation and what draws nothing are left out, and a table of Cyrillic, Greek, Cherokee, small capital, mathematical and full width letters that draw like Latin ones is read as Latin; see [../roadmap/README.md](../roadmap/README.md).
- **One request at a time.** It shows the agent, what the agent wants to do in the agent's own words, and one button per option the agent offered. Requests keep the order they were raised in. The shown request stays until it stops being pending; then the first pending one is shown, and with none the panel closes.
- **The new request is shown.** When a request arrives while the panel is closed, because nothing was pending or because another was put off with later, the panel opens on the request that just arrived. The one put off stays pending and `Tab` reaches it. A request that arrives while the panel is open does not replace the shown one.
- **Several pending.** The caption says which request is shown, a row names the agent of the next one, and `Tab` or a click on that row shows it. *Built choice:* after the last comes the first.
- **Keys.** Each button answers to the key of its kind: allow once `A`, allow always `⇧A`, reject once `D`, reject always `⇧D`. A key that is held answers once: its repeats are ignored. *Built choice:* when an agent offers two options of the same kind, the key answers the first and the others are answered with a click. The core gives each option its key.
- **Keys on any layout.** *Built choice:* a key is the one whose keycap the user sees. A letter is the one the key types on the layout in use, so on French it is the key printed A, where the US layout has Q; on a layout without Latin letters, such as Russian or Greek, it is the letter the same key types on the user's Latin layout, which is the one printed next to the other script. `⇧` is the Shift key held, so Caps Lock never turns Allow once into Always allow. A digit is the digit typed, with or without Shift, or the key in that place of the row of digits or of the keypad, so on French the key printed `1` and `&` answers `1` without Shift. A key held with Command, Control or Option answers nothing.
- **Armed keys.** Keys answer only after the pointer has stayed inside the panel for 400 ms, or at once after a click lands in it, and stop when the pointer leaves, as Focus says. Moving inside the panel neither arms sooner nor starts the wait again; leaving does, so crossing the panel arms nothing.
- **A pause when the request changes.** When the shown request changes, neither a key nor a click answers for 500 ms. That covers a request that appears, when the panel opens or is opened again, the next request after an answer, and the one `Tab` shows. After the pause they answer again if the pointer is still inside; nothing has to be armed twice. Under the hold of the command bar, with no pointer inside, only the request chosen in the bar answers. *Built choice:* a request that takes the place of another by itself, because the one shown was withdrawn or its session closed, is one that opens by itself: it takes no key until a click lands in the panel or the pointer leaves and enters again and stays for the dwell. The next request after an answer, the one `Tab` or a click on the waiting row shows, and a request opened from its row in peek keep the keys, because the user moved there. `Tab`, `esc` and later are never paused: the pause protects answering, so a double press or a double click answers one request and not two. While another request follows, the panel keeps the keyboard during the pause, so the second press is dropped and does not land in the app in front. After the last request the panel closes and gives the keyboard back at once, as Focus says, so there the second press of a doubled key does reach the app in front.
- **Clicks.** A click on a button answers once the pointer has moved inside the panel. A request panel that opens or grows under a resting pointer takes no click until then, so a click that was on its way to the app below still reaches that app.
- **Later.** `esc`, or a click on later, closes the panel. The request stays pending and the badge stays amber. The pointer entering the ear opens the panel again, on the request it showed. *Built choice:* a click on the ear opens it too.
- **Long text.** The description wraps. *Built choice:* past a fixed height it scrolls inside its block, so the buttons stay in place. *Built choice:* it is drawn without the ligatures of the code font, so no two characters the agent sent are merged into one.
- **What is approved is seen.** *Built choice:* while the block holds more than it shows, a line under it says "More below", and neither a key nor a click on an answer that allows answers until the end of the block has been shown, by scrolling or by a block that grew to hold it; those answers are drawn at half strength and without their keycap until then. Keys and clicks that reject, `Tab` and `esc` are not held back: rejecting what was not read is safe. With VoiceOver on, which reads the whole description without scrolling the block, a click still allows. What was read is remembered while the request stays the one shown, also when the panel closes with later and opens on it again; another request starts again. The end shown is not the whole read: a quick scroll to the end counts. A description longer than 8192 characters is cut by the core with a line that says so, and then no answer that allows can be chosen, by key, by click or by an intent sent to the core: the agent asks in its own interface, where it is whole.
- **As it would run.** *Built choice:* the core shows by its code, shaded, every character that acts, hides, reorders or draws nothing, a space other than the plain one included, keeping line breaks and tabs; it underlines every other character outside ASCII, which the panel isolates so that a letter of a right-to-left script reorders nothing around it. A line under the block says what the shading and the underline mean whenever one of them is drawn.
- **Rows of options.** Up to three options share one row when their whole labels fit in it. With more than three, or when three do not fit, there are two rows: the options that allow in the first and the options that reject in the second, each in the order the agent offered them, each with its whole label and its keycap. Four options are two rows of two. *Built choice:* a row is never split again, so when its options still do not fit, which takes more than three that allow or more than three that reject, or labels longer than those of the design, its widest labels are truncated.

### Questions

A question is a request, so everything above holds for it: it opens the panel by itself and never takes the keyboard, it waits in the order requests were raised, `Tab` and the waiting row reach it, later puts it off and the ear shows it again, the keys answer only once armed and never during the pause, a held key answers once, it plays the cue of "needs you", and it ends when it is answered, withdrawn, its session closes or its adapter goes away. What differs follows from having no allow. It is specified in [../roadmap/questions.md](../roadmap/questions.md); each *built choice* below is listed under "Provisional decisions" in [../roadmap/README.md](../roadmap/README.md#provisional-decisions).

- **What it shows.** The agent, that it asks, and the question, in place of the command of a permission. Then one row per option, in the order the agent offered them. There is no code block.
- **No default.** No option is primary, and none is chosen by `↩` or by any key that is not its own: the agent's options carry no allow, so Blossom cannot tell which one is safe.
- **Keys.** The rows answer to `1`, `2`, `3` and `4`, in order, on any layout as "Keys on any layout" above says. *Built choice:* a question has four options at most, so every option has a key.
- **No approval.** Answering a question taps nothing: the tap goes with an approval, and a question has none.
- **What cannot be shown is not asked.** *Built choice:* a question that is blank, that has no option or more than four, two options with the same value or names that draw the same once what draws nothing is left out, or an option with a blank name, is never shown: the agent is told at once that it was cancelled, and asks in its own interface. So is a question that is not a single choice.
- **Long text.** *Built choice:* the question is one line of the agent's text, its breaks made spaces and what hides or reorders it dropped, cut to 240 characters with an ellipsis, and wraps under the header; the name of an option is cut the same way to 40 and drawn on two lines at most.
