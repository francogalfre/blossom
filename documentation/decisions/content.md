# A request may carry what it would do, kept only while it waits and shown only in its panel

**Status:** accepted. Provisional, for the maintainer to confirm: see "What a request would do" in [Provisional decisions](../roadmap/README.md#provisional-decisions), above all whether the preference is on by default.

## Context

A permission request carried one text, its title: the command, or the name of a tool and its path. The user approved an edit of `main.rs` without seeing the edit, and a plan without reading it; Claude Code had both in the `tool_input` of its hook, `old_string` and `new_string`, `content`, `command` and the `plan` of `ExitPlanMode` in Markdown, and the adapter dropped them. [../privacy.md](../privacy.md) promised that of a session only three things were ever shown, and never the text of a command or the content of a file.

The Agent Client Protocol, which Blossom follows where it overlaps, already gives the tool call of `session/request_permission` a `kind`, such as `edit`, `execute` or `switch_mode`, and a `content`: entries of type `diff`, with a `path`, an `oldText` that may be null and a `newText`, and entries of type `content` that hold a block of text.

## Decision

- **The shape is that of ACP.** `toolCall.kind` and `toolCall.content` are read as ACP writes them. Diffs are the changes of files. Text is a command when the kind is `execute` and a plan in Markdown when it is `switch_mode`; with another kind it is not read. An entry or a kind the host cannot read is dropped, and the request stays. [../architecture/protocol.md](../architecture/protocol.md) has the messages.
- **A note goes back only where the adapter asks for one.** An option may say `takesNote`; the answer to it may carry `note`, a text the user typed for the agent, such as why a plan should change. Blossom sends a note only with an option that takes one, never blank and 8 KiB at most.
- **Within version 1.** Every field is optional. A host that does not know them skips them, as it skips any field, and shows the request as before; an adapter that never sends them never gets a note.
- **The core sets the limits and cleans it.** 65,536 characters in all, 2,000 lines, 1,000 characters on a line; what passes is cut and the content says it was cut. Every control character but the line feed and the tab, and every character that hides or reorders text, is shown by its code, `\u{202e}`, so a diff cannot read differently from what it holds. A change keeps the name of its file, never its folder. The SDK cuts the content it sends to a little more than those limits, so the message stays far below the 1 MiB of a line and the host still sees that it was cut.
- **It lives only as long as the request, only in memory.** It is part of the pending request in the notch state and nowhere else. It leaves with the request: answered, cancelled, withdrawn, with its session closed or its adapter gone. It is never written to `state.json` or the configuration, Blossom writes no log, and the diagnostic of About carries no request. Only the request panel and the inbox receive it: the bridge puts it on the request of `ShownRequest` and on the request of a row of `Inbox`, which is the same pending request listed with what else needs the user, see [inbox.md](inbox.md). The inbox draws only the text of a command, and only in the selected row of a request short enough to be answered there; a change and a plan open in the request panel. Peek, the command bar, detail, live and toasts carry the title at most.
- **A preference turns it off.** "Show what a request would do", in Settings > General, is on by default. With it off the core drops the content of a request the moment it arrives, and turning it off drops it from every pending request.
- **A cut content does not change what may be approved.** The title is still what is approved, and a cut title still cannot be allowed in Blossom. The content is an aid to the answer; the panel says when it was cut.

## Threats and the test of each

| Threat | What holds it | Test |
|---|---|---|
| A secret in a file or a command shows on a screen others see, or stays somewhere after the answer | Only the request panel and the row of the request in the inbox receive it, while the request waits; nothing of it is kept | `what_a_request_would_do_reaches_its_panel_and_its_row_in_the_inbox_and_nothing_else` and `a_resolved_request_leaves_nothing_of_what_it_would_do` in `crates/application/src/answering.rs` |
| The user said no, and it shows anyway | The core drops it on arrival, and from pending requests when the preference turns off | `with_the_preference_off_what_a_request_would_do_is_dropped_when_it_arrives` and `turning_the_preference_off_drops_what_pending_requests_would_do`; for the inbox, `the_inbox_carries_what_a_request_would_do_only_while_the_preference_allows` in `crates/application/src/inbox/tests.rs` |
| It reaches a report the user pastes | The diagnostic has no request in it | The same first test reads the diagnostic |
| A huge write fills the memory or a message past the limit of a line, so the request is never answered | The SDK cuts it before it is sent, and the core cuts it again | `characters_past_the_limit_are_dropped_across_the_changes_of_a_request` and `lines_past_the_limit_are_dropped_and_the_content_says_it_was_cut` in `crates/domain`; "past the limits of the host keeps just enough for the host to say it was cut" in `sdks/adapter/tests/content.ts` |
| An escape of a terminal or a right-to-left override makes a diff read as something else | Those characters are shown by their code | `control_characters_and_those_that_reorder_text_are_shown_by_their_code` |
| The path of a file tells where the user keeps their work | Only the file name is kept | `diffs_are_changes_named_by_their_file_without_its_folder` in `crates/infrastructure/src/adapter/content.rs` |
| A note goes to an agent that did not ask for one, or is not what the user typed | Only with an option that takes one, never blank, 8 KiB at most, and only from an intent | `a_note_goes_only_with_an_option_that_takes_one` |

What no test holds: the content is what the adapter says the call would do. Blossom cannot check it against what the agent then runs, as it cannot check the title; an adapter runs as the user and is trusted as any program they run.

## Consequences

- An edit, a write, a command and a plan can be read before they are answered, and the user can tell the agent why they said no.
- [../privacy.md](../privacy.md) no longer says that only three things of a session are ever shown: it says what the request panel shows and for how long.
- The request panel draws it under the title: a diff of each file, the text of a command, and the plan in Markdown; and an option that takes a note opens a field for it. The core decides what is drawn: it computes the diff, line by line with three unchanged lines around each change and the rest folded, `Difference` in `crates/domain/src/request/content/difference`, and reads the Markdown of a plan into blocks and styled spans, `blocks_of` in `crates/domain/src/request/content/plan`, a small reader of the subset an agent writes, headings, paragraphs, lists, tasks, code, emphasis, quotes, rules and pipe tables, so no dependency is added. The reader makes nothing that opens or loads: a link is its text, an image its alternative text. The app draws what the bridge gives, in [../design/panels.md](../design/panels.md).
- The inbox opens by itself, as the request panel does, because it opens in its place when several things wait. It shows the command of a request in the selected row, under the same preference and for the same life, because the user answers that request there; a change of a file and a plan are not drawn in it.
- Rejected: a field of Blossom's own, which no ACP agent sends; keeping the content after the answer, for a history, which would put the content of files on disk; showing it in peek or a toast, which open by themselves; cutting it without saying so; off by default, which would leave the default answer to an edit blind, while the agent's own terminal shows the same text at the same moment.
