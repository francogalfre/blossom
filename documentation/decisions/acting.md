# Blossom may ask an agent to continue, stop or start, only where the user turned it on

**Status:** accepted. It answers decisions 1 and 2 of [../roadmap/acting.md](../roadmap/acting.md); the other decisions of that study are provisional, under "Acting on sessions" in [../roadmap/README.md](../roadmap/README.md#provisional-decisions).

## Context

Until now Blossom only observed: it showed what agents did and answered the requests they raised. The approved design adds a reply to a finished session, a new session from the notch, and Queue, Interrupt and Stop on a session that works. [../product/vision.md](../product/vision.md) said Blossom "runs none of the model calls and edits no code" and is "not a terminal or an editor". The study [../roadmap/acting.md](../roadmap/acting.md) found that each of the six agents offers a way to be continued, interrupted or started by another program, and that the safe way differs from agent to agent.

## Decision

- **Blossom can act on sessions**, through the adapter of each agent: ask an agent of the user to continue a session with a prompt the user typed, to stop the turn it is working on, to start a session in a folder the user chose, and to close a session Blossom started. It never edits code itself and never types into a terminal.
- **Per agent, off by default.** Nothing of this happens for an agent until the user turns acting on for it. The choice is a preference of the user, kept with the adapter in `configuration.json`, under `acting`, by the agent's own identifier; it is not state of the machine.
- **Only what the adapter declares.** An agent declares in the manifest what its adapter can do for it, each apart: start sessions, continue one, cancel a turn. Blossom sends nothing an agent did not declare, and an adapter that declares nothing works as before.
- **Claude Code on the user's subscription.** When Claude Code gains this, its adapter starts the user's own, unmodified `claude`, signed in by the user, and never reads, passes or stores a credential of it. The screen says that it draws on the user's plan, and it is never on by default. Not built yet.

## Consequences

- A prompt only ever leaves Blossom from an intent of the user. No text of a plugin, a run of CI, another adapter or an agent becomes a prompt, and no request of an adapter makes the host send one.
- Each action costs the user what the agent costs: their plan, credits or keys. Blossom retries nothing by itself.
- Agents that Blossom starts live in the process group of their adapter and end with it, as everything an adapter starts.
- The vision, the privacy page and the permissions page say what Blossom may now do and what it never does.
- Rejected: staying an observer only, which leaves every screen of acting out; acting on by default, which would spend the user's plan without asking; typing into the terminal through Accessibility, a permission Blossom refuses to ask for; one switch for every agent, which turns on agents whose way of acting was never checked.

## The reply panel

Built with the screens "Reply to a finished session" and "Steer a session that works"; what it shows is in [../product/notch.md](../product/notch.md#reply).

- **Quick replies are fixed and only fill the field.** Three sentences of the String Catalog, "Run the tests", "Commit this" and "Undo it". A click puts the sentence in the field and sends nothing; `↩` sends it, as it sends what the user typed. "Commit this" and "Undo it" ask the agent for work with consequences, and a chip is easy to hit by mistake, so none leaves on one click. They are constants of the app: no adapter, plugin or session can add, change or fill one. Rejected: sending on click, which makes a misclick a prompt; editing them in settings, which adds a preference and a place to store text before anyone asked for other sentences; leaving them out, which drops what the approved design shows. Editable quick replies come when a user needs other sentences.
- **Stop asks twice.** The first press of `⌘.` or Stop turns the button into "Press again to stop" for three seconds; only a second press within them cancels the turn. Stop ends work in progress and cannot be undone, and `⌘.` lies one key from what is typed. Interrupt needs no second press: it sends only with something typed, so an empty field or a stray key interrupts nothing. Rejected: a dialog, which the notch has nowhere to show and which would take the keyboard; no confirmation, which leaves a destructive action one keystroke away, against the focus rule.
- **What failed gives the text back.** A prompt that the adapter refuses comes back into the field, since the core keeps the text of the user that failed. The field only ever holds what the user typed or a quick reply the user picked.
- **The toast of done takes the pointer.** Until now no toast took the mouse. A toast of done for a session the user can reply to takes it, never the keys, so a click opens the reply. Any other toast is as before.
