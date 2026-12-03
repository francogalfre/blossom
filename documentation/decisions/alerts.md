# A plugin of version 2 draws timers, wakes at a time it sets, alerts and keeps a text

**Status:** accepted, provisional in its limits; listed in [Provisional decisions](../roadmap/README.md#provisional-decisions)

## Context

Until now a plugin only answered when Blossom asked: its indicator was asked about once a minute, it could not say anything by itself, and it forgot everything when it was loaded again. A focus timer needs the opposite of each: a countdown that moves every second, a word when the time is up, and a memory of the segment in progress across a restart of Blossom. The maintainer approved three additions to the contract for that family of plugins (a pomodoro, reminders to take a break, later alerts of other plugins), with the rules in the core, the drawing in the app, and the 13 plugins already listed in the catalog left as they are.

## Decision

**A timer Blossom draws.** An indicator may carry `timer`, `{ "until": T }` or `{ "since": T }`, whole seconds since 1970, at most the last second of 9999; and a panel may hold a block `timers`, rows of a `title`, an optional `subtitle` and a `timer`. The app draws the time and moves it every second with the clock of its theme, only while it is in sight; the plugin is not asked again for it. A countdown stops at zero, and an indicator then shows its `value` in the place of the timer.

**Waking at a time, and an alert.** A plugin that asks for `permissions.alerts` and is granted Alerts by the user may call the host function `alarm` with `{ "at": T }` during any call, and `{}` to take it back. The host keeps one alarm per plugin; when its time comes the core asks the new export `wake`, which answers `{ "alert": { "title", "detail" } }` or `{}`, and an alert becomes a toast of the plugin. The rules are the core's (`crates/application/src/plugin/limit.rs` and `registry.rs`):

| Rule | Value |
|---|---|
| Alerts | a permission of its own, off by default, granted per plugin in the Plugins pane |
| An alarm | at least 60 seconds and at most a day after the moment of the call that sets it; one per plugin, a new one replaces it |
| Wakes | 12 in an hour at most; one past them is put off until the hour allows it |
| Alerts | 6 in an hour at most; one past them is dropped |
| A wake | one call within the limits of every call, asked only of a plugin that is on, loaded and granted Alerts |
| After a restart | an alarm kept in `state.json` is armed again once its plugin is described; one whose time passed while Blossom was closed wakes the plugin once, at once |

**The toast of a plugin** follows the rules of the toasts of sessions in [../product/notch.md](../product/notch.md): one at a time, in order, held 4 seconds, held longer under the pointer; it waits while a panel is open, a request included, and, like a toast of done, is not shown again once a panel interrupted it; it is dropped while the notch hides, and it never ends hiding. It plays the sound of done, only while that sound is on, and never the sound of a request. It carries the tile and the name of its plugin, the word "Plugin", no badge and no state color, takes neither keys nor clicks and has no button.

**A kept text.** A plugin may keep one text of its own, 4096 bytes of UTF-8 at most, with `remember` and read it back with `recall`, without a permission. Blossom keeps it in `state.json` under `plugins`, next to the configuration and never in it, since it belongs to this Mac as the record of the catalog does ([../roadmap/dotfiles.md](../roadmap/dotfiles.md)); it shows its size in the Plugins pane and deletes it with the plugin, and when a module is added over the plugin. A text changed in a call that fails is not kept.

**Version 2.** A plugin that uses any of this says `contractVersion: 2`. A Blossom of version 2 loads plugins of versions 1 and 2, and serves one of version 1 exactly as before: it never reads a timer from it, refuses a block of timers, ignores `alerts` in its manifest, and answers `not_granted` to `alarm`, `recall` and `remember`.

## Why a new version and not an addition

[contract.md](contract.md) says an addition does not change the version, because a host ignores a key it does not know. That holds for a key in an answer, and is why `meters` and `links` stayed in version 1. It does not hold for a plugin that needs a host function: a module that imports `alarm` cannot even be set up on a Blossom that does not link it, and a script that calls `blossom.alarm` throws in the middle of a call. An older Blossom would show either as unreadable, with the name of a function in its detail, or as a plugin that fails now and then. Version 2 is what lets it refuse the plugin when it is described, with the sentence it already has: "It speaks version 2 of the plugin contract, which this Blossom does not." The rule of [contract.md](contract.md) is kept and made precise: the version a plugin says is the version of the host it needs.

## The 13 plugins of the catalog

They keep version 1, their source and their bytes, and pass their tests and the battery as they are. A module of Rust carries the names of its functions, and the linker names a function it folds with an identical one, and lays out its text, after the order of the code of `blossom-protocol` and `blossom-plugin`: any change to either, also one a plugin never calls, changes the bytes of every module of Rust built on them while its code stays the same, and the catalog refuses a published version with other bytes. So neither crate changes: version 2 lives in `crates/contract`, `blossom-contract`, which the host reads and the schema is generated from, and in `sdks/second`, `blossom-second`, the SDK of version 2 in Rust, which holds the few lines of `blossom-plugin` it cannot reach and re-exports the rest. Measured with the flags of the harness against a copy of `main`, the thirteen modules of Rust build to the same bytes, and the file of `plugins/coins` too. The schema is generated from the types of version 2, a superset in which `contractVersion` goes from 1 to 2. The JavaScript SDK keeps `plugin()` and `CONTRACT_VERSION`, generated as 1, and adds `SECOND_CONTRACT_VERSION`, `alarm`, `storage` and `waking`, which no published plugin bundles; the one in AssemblyScript does the same, with `wake` on `Plugin`. The types of the core the harness hands to the tests of plugins (`Access`, `Indicator`, `Row`, `Panel`) keep their fields, so the tests compile as they are: a timer of an indicator is a second answer, `Answer::TimedIndicator`, and timers a block of their own. 

## Threats

| Threat | Mitigation | Test |
|---|---|---|
| An alert as a channel of spam | A permission off by default, 6 alerts and 12 wakes an hour, only from a wake the core asked for, dropped while hiding and after its plugin is turned off or its grant taken back | `a_plugin_alerts_six_times_an_hour_at_most_and_wakes_twelve`, `a_plugin_without_its_alerts_is_never_woken_and_never_alerts`, `an_alert_waits_behind_a_request_and_is_dropped_while_the_notch_hides` in `crates/application/src/plugin/alerting.rs` |
| An alert that passes for a request of an agent, such as "Claude Code needs you" | The toast of a plugin never looks like one of a session: the tile and the name of the plugin, the word "Plugin", no badge, no state color, no button and no keys, and the sound of done at most; the text is one plain line within its limit, like every text of a plugin; the review refuses a plugin that imitates an agent ([../plugins.md](../plugins.md)) | `a_due_alarm_wakes_the_plugin_once_and_its_alert_becomes_a_toast_of_the_plugin` in the core, `a_wake_answers_with_nothing_or_with_an_alert_of_plain_lines` in `crates/infrastructure/src/plugin/translation.rs`, and the window tests of the toast of a plugin in `apps/macos/tests` |
| Waking to stay alive | One alarm per plugin, at least 60 seconds ahead, 12 wakes an hour, each one call within the usual limits of time, work and memory; nothing runs between calls; turning the plugin off or taking back Alerts disarms it | `an_alarm_needs_the_alerts_and_falls_within_its_bounds` in `crates/infrastructure/src/plugin/waking.rs`, and the wake limit above |
| Filling the disk with kept text | 4096 bytes a plugin, refused past it with `too_large`, and a hand-edited `state.json` past it is dropped when it is read; one text per plugin installed, removed with it | `a_plugin_keeps_a_small_text_that_the_next_call_reads_back` and `a_kept_text_past_its_limit_or_a_record_that_cannot_be_read_is_dropped` |
| A kept text that breaks the plugin that reads it, written by an earlier version or by hand | The battery asks every plugin of version 2 with kept texts cut, not JSON, of another shape, nested deep, of controls and at the limit, and fails one that does not answer | `a_plugin_that_trusts_what_it_kept_and_the_alarms_it_asks_for_breaks_them` in `sdks/harness/src/tests.rs` |

## Consequences

- A plugin can be a timer or a reminder, and can tell the user once its time is up, without being asked every second.
- A plugin is no longer only asked when the user does something: it can be asked once at a time it set and the user allowed. [asking.md](asking.md) keeps that as its one exception.
- A plugin of version 2 does not load in an older Blossom, which says why.
- The protocol and the Rust SDK carry two forms of the indicator, the panel, the block and the manifest, one per version. A third version would add a third module, not change these.
- Rejected: these additions inside version 1, which an older Blossom would turn into an unreadable plugin or a call that throws.
- Rejected: version 2 for everyone by raising `CONTRACT_VERSION`, which makes every published plugin say it needs version 2, so an older Blossom refuses plugins that use nothing new.
- The entry of the catalog says `alerts` for a version built after December 2026, once the build kept what is published ([catalog.md](catalog.md#keeping-what-is-published)) and a field of `blossom-protocol` no longer gave the published plugins other bytes. An entry published before, such as `focus` 0.1.0 and `breaks` 0.1.0, is kept as it was and says nothing; theirs says it with their next version. A plugin from the catalog that asks for them is still added with the switch off, as any other. The pane lists Alerts with the entry before it is added, and Blossom refuses a module that says otherwise than its entry.
- A later change to `blossom-protocol` or `blossom-plugin` changes the bytes of a plugin in Rust built again, not of one published: the catalog keeps those as they were.
- Rejected: a timer the plugin moves itself, asked every second, which costs a call a second and wakes the plugin for nothing.
- Rejected: alerts from any answer, a command or an indicator, which would let a plugin alert whenever it is asked; only a wake alerts.
- Rejected: the kept text in `configuration.json`, which is meant to be shared between Macs and edited by hand, and a file per plugin, which grows the folder of Blossom with what it cannot list.
- Rejected: a sound of its own for an alert, which would need a fourth switch; the sound of done says the same.
