# A question travels as the form elicitation of ACP, one property for each question

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions). It answers the open question "How does a question request travel in the protocol, and what can the user answer?" of [../roadmap/README.md](../roadmap/README.md).

## Context

The teaser shows an agent asking "Which database should I use?" with numbered options. The protocol carried only permissions, whose options are kinds of allow and reject. The Agent Client Protocol, which Blossom follows where it overlaps, stabilized elicitation in July 2026: `elicitation/create`, in form mode a message and a flat schema whose single choice is a string property with `oneOf` or `enum`, answered with `accept`, `decline` or `cancel`. What the research found is in [../roadmap/questions.md](../roadmap/questions.md).

## Decision

- An adapter asks with `elicitation/create` in form mode, scoped to a session, with one to four properties, each a question. A property with `oneOf` or `enum` is a single choice of one to four options, and with `takesText` the user may type an answer instead; a string property with neither is answered by typing. With one property the `message` is the question; with several each property's `title` is its question, and they are asked in the order of their names. Blossom answers `accept` with each property set to the value of the option the user chose or to what they typed, 8 KiB at most, or `cancel` in every case where it answers a permission `cancelled`. A typed answer equal to the value of an option reads as that option.
- Blossom never answers `decline`. The panel offers no way to refuse a question; later keeps it pending.
- Any other elicitation Blossom can read, a URL, a request outside a session, no property or more than four, several properties one of which has no title, a property that is not a string, more than four options, two with the same value or with names that draw the same once what draws nothing is left out, or a blank question or name, is answered `cancel` at once and never shown. Blossom has no error responses to send `-32602` with.
- Blossom does not advertise `clientCapabilities.elicitation` at initialization, which carries no client capabilities at all.
- In the core a question is the second kind of request. It shares the identifier of an option, the intent that resolves a request, the outcome, withdrawal and the panel with a permission. Only how the adapter host answers differs: it remembers which kind of response each request takes.

## Consequences

- An agent that already speaks ACP asks Blossom the way it asks an editor, within the subset above, and finds out at once when Blossom cannot ask.
- A question has no option that allows, so it is never an approval and never primary; the panel decides nothing about which answer is safe.
- What Blossom refuses is asked in the agent's own interface, never lost: the adapter gets `cancel` and goes on as without Blossom.
- An adapter cannot tell from initialization whether its host reads questions. Every adapter Blossom runs ships with it; one that runs against an older host gets no answer, as for any message the host does not know.
- The panel asks several questions one at a time, with "Question 2 of 3" and a way back, and sends them together with the intent `AnswerQuestions` once the last is answered; a question of one choice goes the same way. The row to type in answers to the digit after the last option, so up to `5`. See [../product/notch.md](../product/notch.md#questions).
- Several questions and typed answers were added within version 1: a host that does not know them answers `cancel` to several properties and to a property without options, as it did, and shows a choice that takes text as a plain choice, so the adapter goes on as before. See [content.md](content.md) for the note that goes with a permission.
- Rejected: `session/request_permission` with options of a new kind, which ACP keeps for permissions and which would let a question pass for an allow. A message of Blossom's own, which no ACP agent sends. Cutting a long list of options to four, which would hide some of the agent's answers. A `decline` button, which nothing asked for.
