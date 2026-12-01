# The core introduces Blossom once, and writes the first configuration to know it did

**Status:** accepted

## Context

[launch.md](launch.md) puts first launch in the notch, and [login.md](login.md) says opening at login is offered there. Neither says when a launch is the first one, how Blossom knows it already introduced itself, what the introduction does when something else wants the notch, or how the user moves through it.

The owner decided four things before he left:

- It is shown only the first time Blossom starts without a configuration.
- It never takes the keyboard by itself. The user moves through it with the pointer, or with keys after a hover or a click, like the rest of the notch.
- It can be closed at any step, and it does not come back.
- Nothing is registered with the system while the tests run.

The rest was decided while he was away and is listed in [../roadmap/README.md](../roadmap/README.md).

## Decision

- **The rules are in the core.** The notch state holds the step of the introduction, or none. The reducer moves it, the snapshot carries it as a form of panel, and the app draws it and sends intents.
- **A launch is the first when there is no configuration.** The configuration store says whether what it loaded is new, which for the file store means the file does not exist. A file that holds anything, also one written by hand with adapters and no preferences, is not new.
- **The first configuration is written when the notch starts.** The core saves the default preferences in the same step that starts the introduction. So the second launch finds a configuration and shows nothing, whatever happened in the first: finished, closed, or quit halfway. When that write fails the settings window says "Not saved", the next change writes it, and until one does the next launch introduces Blossom again.
- **Three steps:** welcome, agents, opening at login. `ContinueIntroduction` goes to the next one and ends the introduction after the last. `CloseIntroduction` ends it at any step. Neither does anything unless the introduction is what the notch shows.
- **Agents shows the adapters of the notch state**, each with the tile of its first agent, its name and what it is doing, and a way to the settings window, where one is added. On a fresh install the list is empty and says so.
- **Opening at login is offered with the preference itself.** The last step shows "Open Blossom at login" unchecked. Taking it sends `ChangePreference`, as the switch of the General pane does, and the app tells the system as it does for that switch. Continuing or closing leaves it as it is, so return and esc never accept it.
- **A request comes first.** The introduction is shown only while no other panel is open. A request that arrives opens its panel over it, and the introduction is back at the same step when that panel closes, answered or put off with `esc`. A request put off waits on the ear, as under any other panel: a hover or a click on the introduction does not open it again, and the ear does once the introduction ends. It is not shown while the notch hides, and comes back when it stops hiding. No peek and no context menu open over it.
- **Focus.** The panel opens by itself, always: nobody asks for it. So it takes no key until the pointer hovers or clicks, and the app treats it as opened by itself without asking the core. A step that changes pauses answers like a request that changes: for half a second neither return nor a click on the button continues, and the offer cannot be taken. `esc` closes at any moment. The panel opens without taking focus, so each step is announced to VoiceOver when it appears, its place and its heading, "Step 1 of 3. Blossom lives up here", as a request is.

## Consequences

- First launch never runs twice, because the file exists from the first second.
- Blossom writes a configuration file the first time it starts without one, also in a development run without `BLOSSOM_CONFIGURATION`. Before, the file was written only when a preference changed. The file holds the defaults and nothing else.
- To see the introduction, start the app with `BLOSSOM_CONFIGURATION` naming a file that does not exist, in a folder that may be written. `bun run dev` names a file that exists and shows none.
- A user who wrote the configuration by hand before the first launch, as [`../../adapters/claude/README.md`](../../adapters/claude/README.md) describes, is never introduced. The file is his.
- The step the design calls keyboard is not built. When the introduction was built nothing registered the global shortcut; the command bar now does, on the integration branch, so both exist and the owner decides whether there are four steps or the offer moves. Until he does, opening at login keeps the third place and the shortcut is not taught.
- The agents step does not find agents installed on the Mac. Blossom has no list of adapters it knows how to launch yet, so the step shows what is configured and sends the user to the Agents pane.
- Taking the offer in a development run adds the Debug build to the login items, as the switch in settings does. The tests never do: the login item takes its registrar as closures, and the test that goes through the real core injects them.
- Rejected: a flag in the configuration that says the introduction was seen. The file itself already says it, and a flag is one more thing a hand-written file can lack.
- Rejected: writing the configuration when the introduction ends. A user who quits at the first step would be introduced again, and "never runs twice" would depend on how the first launch ended.
- Rejected: keeping a request waiting under the introduction, as under the context menu. An agent would stay blocked while the user reads a welcome.
