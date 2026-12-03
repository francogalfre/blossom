# The core decides the mode of the notch

**Status:** accepted

## Context

The notch shows one thing at a time: the ear, a live session, a toast, a panel, or nothing. Which one is a rule of the product, the table "Changing mode" of [../product/notch.md](../product/notch.md), and Windows and Linux will need the same rule. The presentation model of the macOS app could hold part of it: whether the request panel is open and which request it shows.

Two things the rule depends on do not come from an adapter or from an intent: time, because a toast leaves after a while, and what only the platform can see, such as a full screen app in front. The reducer has no clock and no window server.

## Decision

The mode is a projection of the notch state, `Mode`, computed in the application layer next to `Ear`. The state holds what the projection needs: the queue of toasts, which form of panel is open and whether it opened by itself, which pending request the request panel shows, and whether a full screen app is in front. The bridge delivers the mode in every snapshot with what it needs to render.

- **One mode at a time, in this order.** An open panel; then hidden, while the notch is concealed; then the first toast of the queue; then live, with a working session, the one that has worked longest when several do, a session of an agent before a run, and no run while a session of an agent needs you; then idle.
- **Concealed.** The notch is concealed while "Hide until something needs you" is on, or a full screen app is in front and "Hide in full screen apps" is on, and nothing needs you or failed. While it is concealed no panel is open and no toast waits.
- **The state settles after every event.** A toast that stopped being true leaves the queue: its session is gone or changed status. A panel whose subject is gone closes or falls back: the request panel closes with the last pending request, detail falls back to peek, and peek closes with the ear.
- **Time and what the platform sees enter as signals.** A signal is an event the app reports and the user did not ask for: a toast was held for its duration, a cue was held for its own, a full screen app came to the front or left it, or an app that fills the screen did, the pointer moved onto a toast or off it. The durations are theme tokens, except how long a toast is held, which the core gives with the toast by its kind; either way the app owns the clock and the core owns what happens when it runs out.
- **The pointer enters as intents.** The app reports that the pointer engaged, rested or moved away. What that opens or closes is decided in the reducer.

## Consequences

- Every row of the table is a reducer test, and no platform can disagree about it.
- The presentation model keeps no state of its own about the request panel. It shows the mode it was given and sends intents.
- The app still measures the delays: how long the pointer rests before it counts, how long a toast is held. It reports that they elapsed and decides nothing.
- A toast carries a number, so a report that arrives late names the toast it was about and is ignored once another one is first.
- Sounds follow the same split. The reducer raises a numbered cue when a toast is queued or a request arrives. The snapshot carries the latest cue with what the preferences allow, and the app plays a number once. The app holds a cue it played for a duration of the theme and reports the end of the hold as a signal, and while a cue is held the reducer raises another only if it has a sound the user would otherwise miss. The app reads only the newest snapshot, so of two cues raised together it plays the second, and this rule is what makes the second the one that matters. Approving a request, and the pointer that opens peek, are counted apart from the cues as taps: the snapshot carries the latest tap next to the latest cue, each with its number, and the app plays each number once. So a tap, which answers what the user just did, neither waits for a hold nor replaces a sound the app has not played.
- The context menu of the ear is a fourth form of panel, although the roadmap listed it for the platform and presentation layers only: it needs the number of finished sessions, and what happens when a request arrives under it is the same rule as for peek. The bridge carries it like the other forms. Which of its items is selected stays in the view.
- The mode `command` is the command bar: it comes before every other mode, an open panel and hidden included, and its state is the form of the open panel, with the query and the selected command. See Command in [../product/notch.md](../product/notch.md).
- Rejected: a clock port in the core. The reducer would stop being a pure function of its events, and the durations would leave the theme.
- Rejected: leaving the open panel in the presentation model. [state.md](state.md) already rejects view models that own state.
