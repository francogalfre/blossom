use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::*;
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{self, Mode};
use crate::preferences::PreferenceChange;
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{NotchState, PanelForm};

#[test]
fn indicators_are_asked_when_peek_opens_and_not_again_until_they_age() {
    let (opened, asked) = step(with_plugins(), rest_pointer());
    assert_eq!(opened.panel, Some(PanelForm::Peek));
    assert_eq!(asked, [ask(&opened, "tally", Question::Indicator)]);
    assert_eq!(opened.plugins.indicator_round, 1);

    let (closed, _) = step(opened, Event::IntentReceived(Intent::MovePointerAway));
    let (opened_again, asked_again) = step(closed, rest_pointer());
    assert_eq!(asked_again, []);
    assert_eq!(opened_again.plugins.indicator_round, 1);

    let (closed, _) = step(opened_again, Event::IntentReceived(Intent::MovePointerAway));
    let (still_fresh, _) = step(closed, aged(0));
    let (opened_early, asked_early) = step(still_fresh, rest_pointer());
    assert_eq!(asked_early, []);

    let (closed, _) = step(opened_early, Event::IntentReceived(Intent::MovePointerAway));
    let (stale, asked_by_aging) = step(closed, aged(1));
    assert_eq!(asked_by_aging, []);
    let (opened_late, asked_late) = step(stale, rest_pointer());
    assert_eq!(
        asked_late,
        [ask(&opened_late, "tally", Question::Indicator)]
    );
    assert_eq!(opened_late.plugins.indicator_round, 2);
}

#[test]
fn nothing_is_asked_of_a_plugin_by_itself() {
    let mut state = with_plugins();
    for event in [
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("session".to_owned()),
            status: SessionStatus::Completed,
            reason: None,
            at: EpochMilliseconds(0),
        },
        Event::IntentReceived(Intent::EngagePointer),
        Event::IntentReceived(Intent::DismissFinishedSessions),
        manage(PluginIntent::Enable(named("silent"))),
        answered(
            &with_plugins(),
            "tally",
            Question::Indicator,
            Ok(Answer::Indicator(None)),
        ),
        aged(0),
    ] {
        let (next, asked) = step(state, event.clone());
        assert_eq!(asked, [], "{event:?}");
        state = next;
    }
}

#[test]
fn peek_that_opens_without_the_user_asks_nothing() {
    let second = Event::SessionStarted(Session {
        identifier: SessionIdentifier("second".to_owned()),
        agent_identifier: AgentIdentifier("agent".to_owned()),
        status: SessionStatus::Working,
        title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(0),
        turn_began: EpochMilliseconds(0),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        terminal: None,
        context: Vec::new(),
        given_title: None,
        running_subagents: 0,
        changes: None,
        steps: Vec::new(),
        output: Output::default(),
    });
    let (state, _) = step(with_plugins(), second);
    let (state, _) = step(state, rest_pointer());
    let (detail, _) = step(
        state,
        Event::IntentReceived(Intent::OpenSession(SessionIdentifier("second".to_owned()))),
    );
    let (stale, _) = step(detail, aged(1));
    assert_ne!(stale.panel, Some(PanelForm::Peek));

    let (settled, asked) = step(
        stale,
        Event::SessionClosed(SessionIdentifier("second".to_owned())),
    );

    assert_eq!(settled.panel, Some(PanelForm::Peek));
    assert_eq!(asked, []);
}

#[test]
fn peek_the_user_goes_back_to_from_detail_asks_stale_indicators() {
    let second = Event::SessionStarted(Session {
        identifier: SessionIdentifier("second".to_owned()),
        agent_identifier: AgentIdentifier("agent".to_owned()),
        status: SessionStatus::Working,
        title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(0),
        turn_began: EpochMilliseconds(0),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        terminal: None,
        context: Vec::new(),
        given_title: None,
        running_subagents: 0,
        changes: None,
        steps: Vec::new(),
        output: Output::default(),
    });
    let (state, _) = step(with_plugins(), second);
    let (state, _) = step(state, rest_pointer());
    let (detail, _) = step(
        state,
        Event::IntentReceived(Intent::OpenSession(SessionIdentifier("second".to_owned()))),
    );
    let (stale, _) = step(detail, aged(1));

    let (back, asked) = step(stale, Event::IntentReceived(Intent::ShowSessions));

    assert_eq!(back.panel, Some(PanelForm::Peek));
    assert_eq!(asked, [ask(&back, "tally", Question::Indicator)]);
}

#[test]
fn an_indicator_that_failed_is_asked_again_when_peek_opens_again() {
    let (opened, _) = step(with_plugins(), rest_pointer());
    let (cut_off, _) = step(
        opened.clone(),
        answered(
            &opened,
            "tally",
            Question::Indicator,
            Err(PluginFailure::Exhausted),
        ),
    );
    assert!(!plugin(&cut_off, "tally").is_indicator_fresh);

    let (closed, _) = step(cut_off, Event::IntentReceived(Intent::MovePointerAway));
    let (reopened, asked) = step(closed, rest_pointer());

    assert_eq!(asked, [ask(&reopened, "tally", Question::Indicator)]);
}

#[test]
fn an_indicator_is_kept_as_answered_and_nothing_to_say_is_nothing() {
    let said = Indicator {
        label: "Tally".to_owned(),
        value: "3".to_owned(),
    };
    let answer = Ok(Answer::Indicator(Some(said.clone())));

    let (state, _) = step(
        with_plugins(),
        answered(&with_plugins(), "tally", Question::Indicator, answer),
    );
    assert_eq!(plugin(&state, "tally").indicator, Some(said));

    let silence = Ok(Answer::Indicator(None));
    let (state, _) = step(
        state.clone(),
        answered(&state, "tally", Question::Indicator, silence),
    );
    assert_eq!(plugin(&state, "tally").indicator, None);
    assert_eq!(plugin(&state, "tally").unavailability, None);
}

#[test]
fn a_command_runs_only_when_the_user_picks_one_the_plugin_declares() {
    let state = with_plugins();

    assert_eq!(
        step(state.clone(), run("tally", "add")).1,
        [ask(&state, "tally", Question::Command(command("add")))]
    );
    for (name, picked) in [
        ("tally", "delete-everything"),
        ("off", "add"),
        ("broken", "add"),
        ("missing", "add"),
    ] {
        assert_eq!(step(state.clone(), run(name, picked)).1, [], "{name}");
    }
}

#[test]
fn picking_a_command_makes_the_indicator_stale_and_its_answer_does_not() {
    let (opened, _) = step(with_plugins(), rest_pointer());
    assert!(plugin(&opened, "tally").is_indicator_fresh);

    let (picked, _) = step(opened, run("tally", "add"));
    assert!(!plugin(&picked, "tally").is_indicator_fresh);

    let (closed, _) = step(picked, Event::IntentReceived(Intent::MovePointerAway));
    let (asked_again, asked) = step(closed, rest_pointer());
    assert_eq!(asked, [ask(&asked_again, "tally", Question::Indicator)]);

    let nothing = Ok(Answer::Command(None));
    let (answered_late, _) = step(
        asked_again.clone(),
        answered(
            &asked_again,
            "tally",
            Question::Command(command("add")),
            nothing,
        ),
    );
    assert!(plugin(&answered_late, "tally").is_indicator_fresh);

    let (undeclared, _) = step(answered_late, run("tally", "delete-everything"));
    assert!(plugin(&undeclared, "tally").is_indicator_fresh);
}

#[test]
fn a_grant_or_a_revocation_asks_for_the_indicator_the_next_time_peek_opens() {
    let said = Indicator {
        label: "Tally".to_owned(),
        value: "3".to_owned(),
    };
    let (opened, _) = step(with_plugins(), rest_pointer());
    let (answered_once, _) = step(
        opened.clone(),
        answered(
            &opened,
            "tally",
            Question::Indicator,
            Ok(Answer::Indicator(Some(said.clone()))),
        ),
    );
    let (closed, _) = step(
        answered_once,
        Event::IntentReceived(Intent::MovePointerAway),
    );

    for (change, kept) in [
        (
            PluginIntent::Grant {
                plugin: named("tally"),
                capability: Capability::Network,
            },
            Some(said.clone()),
        ),
        (
            PluginIntent::Revoke {
                plugin: named("tally"),
                capability: Capability::Network,
            },
            None,
        ),
    ] {
        let (changed, _) = step(closed.clone(), manage(change));
        assert!(!plugin(&changed, "tally").is_indicator_fresh);
        assert_eq!(plugin(&changed, "tally").indicator, kept);

        let (reopened, asked) = step(changed, rest_pointer());
        assert_eq!(asked, [ask(&reopened, "tally", Question::Indicator)]);
    }
}

#[test]
fn a_changed_setting_asks_for_the_indicator_the_next_time_peek_opens() {
    let state = with_plugins();
    let mut description = state.plugins.description(&named("tally")).cloned().unwrap();
    description.settings = vec![Setting {
        key: SettingKey("step".to_owned()),
        title: "Step".to_owned(),
        help: None,
        default: "1".to_owned(),
    }];
    let state = reduce(
        state,
        Event::PluginReported(PluginReport::Installed {
            identifier: named("tally"),
            description,
        }),
    );
    let (opened, _) = step(state, rest_pointer());
    let (closed, _) = step(opened, Event::IntentReceived(Intent::MovePointerAway));
    let (changed, _) = step(
        closed,
        manage(PluginIntent::ChangeSetting {
            plugin: named("tally"),
            key: SettingKey("step".to_owned()),
            value: "2".to_owned(),
        }),
    );
    assert!(!plugin(&changed, "tally").is_indicator_fresh);
    let (reopened, asked) = step(changed, rest_pointer());
    let [PluginTask::Ask { access, .. }] = asked.as_slice() else {
        panic!("peek did not ask the indicator: {asked:?}");
    };
    assert_eq!(access.settings[&SettingKey("step".to_owned())], "2");
    assert!(plugin(&reopened, "tally").is_indicator_fresh);
}

#[test]
fn a_command_that_answers_with_a_panel_opens_it_once_and_only_where_it_was_picked() {
    let answer = || Ok(Answer::Command(Some(panel("add"))));
    let (picked, _) = step(with_plugins(), run("tally", "reset"));

    let (state, asked) = step(
        picked.clone(),
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            answer(),
        ),
    );

    assert_eq!(asked, []);
    assert_eq!(
        state.plugins.panel,
        Some(OpenPanel {
            plugin: named("tally"),
            content: PanelContent::Shown(panel("add")),
        })
    );

    let (unasked, _) = step(
        with_plugins(),
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            answer(),
        ),
    );
    assert_eq!(unasked.plugins.panel, None);

    let (closed, _) = step(picked.clone(), manage(PluginIntent::ClosePanel));
    let (late, _) = step(
        closed,
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            answer(),
        ),
    );
    assert_eq!(late.plugins.panel, None);

    let (elsewhere, _) = step(picked.clone(), manage(PluginIntent::Enable(named("off"))));
    let (elsewhere, _) = step(elsewhere, manage(PluginIntent::OpenPanel(named("off"))));
    let (kept, _) = step(
        elsewhere,
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            answer(),
        ),
    );
    assert_eq!(
        kept.plugins.panel.map(|open| open.plugin),
        Some(named("off"))
    );
}

#[test]
fn a_panel_is_asked_when_it_opens_and_forgotten_when_it_closes() {
    let (loading, asked) = step(
        with_plugins(),
        manage(PluginIntent::OpenPanel(named("tally"))),
    );
    assert_eq!(asked, [ask(&loading, "tally", Question::Panel)]);
    assert_eq!(
        loading.plugins.panel,
        Some(OpenPanel {
            plugin: named("tally"),
            content: PanelContent::Loading,
        })
    );

    let (shown, _) = step(
        loading.clone(),
        answered(
            &loading,
            "tally",
            Question::Panel,
            Ok(Answer::Panel(panel("add"))),
        ),
    );
    assert_eq!(
        shown.plugins.panel.as_ref().map(|open| &open.content),
        Some(&PanelContent::Shown(panel("add")))
    );

    let (closed, asked) = step(shown, manage(PluginIntent::ClosePanel));
    assert_eq!(asked, []);
    assert_eq!(closed.plugins.panel, None);

    let (late, _) = step(
        closed.clone(),
        answered(
            &closed,
            "tally",
            Question::Panel,
            Ok(Answer::Panel(panel("add"))),
        ),
    );
    assert_eq!(late.plugins.panel, None);
}

#[test]
fn a_plugin_without_a_panel_opens_none() {
    for name in ["silent", "off", "broken", "missing"] {
        let (state, asked) = step(with_plugins(), manage(PluginIntent::OpenPanel(named(name))));

        assert_eq!(asked, [], "{name}");
        assert_eq!(state.plugins.panel, None, "{name}");
    }
}

#[test]
fn a_command_that_answers_nothing_under_its_open_panel_asks_the_panel_again() {
    let (open, _) = step(
        with_plugins(),
        manage(PluginIntent::OpenPanel(named("tally"))),
    );
    let nothing = || {
        answered(
            &with_plugins(),
            "tally",
            Question::Command(command("add")),
            Ok(Answer::Command(None)),
        )
    };

    assert_eq!(
        step(open, nothing()).1,
        [ask(&with_plugins(), "tally", Question::Panel)]
    );
    assert_eq!(step(with_plugins(), nothing()).1, []);
}

#[test]
fn a_plugin_that_is_cut_off_is_unavailable_until_it_answers_again() {
    let said = Ok(Answer::Indicator(Some(Indicator {
        label: "Tally".to_owned(),
        value: "3".to_owned(),
    })));
    let (state, _) = step(
        with_plugins(),
        answered(&with_plugins(), "tally", Question::Indicator, said.clone()),
    );
    let (state, _) = step(state, manage(PluginIntent::OpenPanel(named("tally"))));

    let (cut_off, asked) = step(
        state.clone(),
        answered(
            &state,
            "tally",
            Question::Panel,
            Err(PluginFailure::Exhausted),
        ),
    );
    assert_eq!(asked, []);
    assert_eq!(
        plugin(&cut_off, "tally").unavailability,
        Some(PluginFailure::Exhausted)
    );
    assert_eq!(plugin(&cut_off, "tally").indicator, None);
    assert_eq!(
        cut_off.plugins.panel.as_ref().map(|open| &open.content),
        Some(&PanelContent::Unavailable)
    );
    assert_eq!(plugin(&cut_off, "silent").unavailability, None);

    let (back, _) = step(
        cut_off.clone(),
        answered(&cut_off, "tally", Question::Indicator, said),
    );
    assert_eq!(plugin(&back, "tally").unavailability, None);
    assert!(plugin(&back, "tally").indicator.is_some());
}

#[test]
fn a_panel_with_a_button_for_a_command_the_plugin_does_not_declare_is_refused() {
    let (state, _) = step(
        with_plugins(),
        manage(PluginIntent::OpenPanel(named("tally"))),
    );

    let (state, _) = step(
        state.clone(),
        answered(
            &state,
            "tally",
            Question::Panel,
            Ok(Answer::Panel(panel("format-disk"))),
        ),
    );

    assert!(matches!(
        plugin(&state, "tally").unavailability,
        Some(PluginFailure::Invalid(_))
    ));
    assert_eq!(
        state.plugins.panel.as_ref().map(|open| &open.content),
        Some(&PanelContent::Unavailable)
    );
}

#[test]
fn turning_a_plugin_off_unloads_it_and_forgets_what_it_said() {
    let said = Ok(Answer::Indicator(Some(Indicator {
        label: "Tally".to_owned(),
        value: "3".to_owned(),
    })));
    let (state, _) = step(with_plugins(), rest_pointer());
    let (state, _) = step(
        state.clone(),
        answered(&state, "tally", Question::Indicator, said.clone()),
    );
    let (on, _) = step(state, manage(PluginIntent::OpenPanel(named("tally"))));

    let (off, asked) = step(on.clone(), manage(PluginIntent::Disable(named("tally"))));

    assert_eq!(asked, [unload(&off, "tally")]);
    assert_eq!(plugin(&off, "tally").indicator, None);
    assert!(!plugin(&off, "tally").is_indicator_fresh);
    assert_eq!(off.plugins.panel, None);

    let (late, _) = step(
        off.clone(),
        answered(&on, "tally", Question::Indicator, said.clone()),
    );
    assert_eq!(plugin(&late, "tally").indicator, None);

    let (on_again, _) = step(late.clone(), manage(PluginIntent::Enable(named("tally"))));
    let (late_again, _) = step(
        on_again.clone(),
        answered(
            &on,
            "tally",
            Question::Indicator,
            Err(PluginFailure::Exhausted),
        ),
    );
    assert_eq!(plugin(&late_again, "tally").unavailability, None);
    let (current, _) = step(
        on_again.clone(),
        answered(&on_again, "tally", Question::Indicator, said),
    );
    assert!(plugin(&current, "tally").indicator.is_some());
    assert_eq!(
        step(late, manage(PluginIntent::Disable(named("tally")))).1,
        []
    );
}

#[test]
fn a_module_that_replaces_a_plugin_unloads_the_one_it_replaces() {
    let replaced = Event::PluginReported(PluginReport::Installed {
        identifier: named("tally"),
        description: description(Contributions::default()),
    });
    let added = Event::PluginReported(PluginReport::Installed {
        identifier: named("weather"),
        description: description(Contributions::default()),
    });

    let (state, asked) = step(with_plugins(), replaced);
    assert_eq!(asked, [unload(&state, "tally")]);
    assert_ne!(
        state.plugins.generation_of(&named("tally")),
        with_plugins().plugins.generation_of(&named("tally"))
    );
    assert_eq!(step(with_plugins(), added).1, []);
}

#[test]
fn the_panel_of_a_plugin_is_a_panel_of_the_notch_opened_over_nothing_or_peek() {
    let (opened, asked) = step(
        with_plugins(),
        manage(PluginIntent::OpenPanel(named("tally"))),
    );
    assert_eq!(opened.panel, Some(PanelForm::Plugin(named("tally"))));
    assert!(!opened.has_panel_opened_by_itself);
    assert_eq!(asked, [ask(&opened, "tally", Question::Panel)]);
    let Mode::Panel(mode::Panel::Plugin(shown)) = Mode::from(&opened) else {
        panic!("the notch does not show the panel of the plugin");
    };
    assert_eq!(shown.plugin, named("tally"));
    assert_eq!(shown.content, PanelContent::Loading);

    let (peeking, _) = step(with_plugins(), rest_pointer());
    let (from_peek, asked) = step(peeking, manage(PluginIntent::OpenPanel(named("tally"))));
    assert_eq!(from_peek.panel, Some(PanelForm::Plugin(named("tally"))));
    assert!(!from_peek.has_panel_opened_by_itself);
    assert_eq!(asked, [ask(&from_peek, "tally", Question::Panel)]);

    let (in_the_bar, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    let (still_in_the_bar, asked) =
        step(in_the_bar, manage(PluginIntent::OpenPanel(named("tally"))));
    assert!(matches!(
        still_in_the_bar.panel,
        Some(PanelForm::Command(_))
    ));
    assert_eq!(still_in_the_bar.plugins.panel, None);
    assert_eq!(asked, []);
}

#[test]
fn whatever_closes_the_plugin_panel_closes_it_in_the_registry_too() {
    let (opened, _) = step(
        with_plugins(),
        manage(PluginIntent::OpenPanel(named("tally"))),
    );
    for event in [
        Event::IntentReceived(Intent::MovePointerAway),
        Event::IntentReceived(Intent::ToggleCommandBar),
        Event::IntentReceived(Intent::StepBack),
        manage(PluginIntent::ClosePanel),
        manage(PluginIntent::Disable(named("tally"))),
        manage(PluginIntent::Remove(named("tally"))),
    ] {
        let (closed, _) = step(opened.clone(), event.clone());
        assert!(
            !matches!(closed.panel, Some(PanelForm::Plugin(_))),
            "{event:?}"
        );
        assert_eq!(closed.plugins.panel, None, "{event:?}");

        let shown = Panel {
            title: "Tally".to_owned(),
            subtitle: None,
            blocks: Vec::new(),
        };
        let (late, _) = step(
            closed,
            answered(&opened, "tally", Question::Panel, Ok(Answer::Panel(shown))),
        );
        assert!(
            !matches!(late.panel, Some(PanelForm::Plugin(_))),
            "{event:?}"
        );
    }
}

#[test]
fn a_command_that_answers_with_a_panel_opens_it_only_over_nothing() {
    let shown = Panel {
        title: "Tally".to_owned(),
        subtitle: None,
        blocks: Vec::new(),
    };
    let (picked, _) = step(with_plugins(), run("tally", "reset"));
    let (opened, _) = step(
        picked.clone(),
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            Ok(Answer::Command(Some(shown.clone()))),
        ),
    );
    assert_eq!(opened.panel, Some(PanelForm::Plugin(named("tally"))));
    assert!(opened.has_panel_opened_by_itself);
    assert!(!Mode::from(&opened).keeps_the_keys_where_the_panel_was());

    let (peeking, _) = step(picked.clone(), rest_pointer());
    let (still_peeking, _) = step(
        peeking,
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            Ok(Answer::Command(Some(shown))),
        ),
    );
    assert_eq!(still_peeking.panel, Some(PanelForm::Peek));
    assert_eq!(still_peeking.plugins.panel, None);
}

#[test]
fn a_request_waits_under_the_plugin_panel_and_opens_when_it_closes() {
    let (opened, _) = step(
        with_plugins(),
        manage(PluginIntent::OpenPanel(named("tally"))),
    );
    let (asked, _) = step(opened, Event::RequestRaised(request()));
    assert_eq!(asked.panel, Some(PanelForm::Plugin(named("tally"))));

    for closing in [
        manage(PluginIntent::ClosePanel),
        Event::IntentReceived(Intent::MovePointerAway),
        Event::IntentReceived(Intent::StepBack),
    ] {
        let (closed, _) = step(asked.clone(), closing.clone());
        assert_eq!(closed.panel, Some(PanelForm::Request), "{closing:?}");
        assert_eq!(closed.plugins.panel, None, "{closing:?}");
    }
}

#[test]
fn the_plugin_panel_opens_over_no_other_panel_and_no_hidden_notch() {
    let (answering, _) = step(with_plugins(), Event::RequestRaised(request()));
    let (still_answering, asked) = step(answering, manage(PluginIntent::OpenPanel(named("tally"))));
    assert_eq!(still_answering.panel, Some(PanelForm::Request));
    assert_eq!(still_answering.plugins.panel, None);
    assert_eq!(asked, []);

    let (picked, _) = step(with_plugins(), run("tally", "reset"));
    let (hidden, _) = step(
        picked.clone(),
        Event::IntentReceived(Intent::ChangePreference(
            PreferenceChange::HidesUntilNeeded(true),
        )),
    );
    let shown = Panel {
        title: "Tally".to_owned(),
        subtitle: None,
        blocks: Vec::new(),
    };
    let (still_hidden, _) = step(
        hidden,
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            Ok(Answer::Command(Some(shown))),
        ),
    );
    assert_eq!(still_hidden.panel, None);
    assert_eq!(still_hidden.plugins.panel, None);
}

#[test]
fn an_answer_never_takes_the_place_of_the_panel_of_another_plugin() {
    let (picked, _) = step(with_plugins(), run("tally", "reset"));
    let (other, _) = step(picked.clone(), manage(PluginIntent::Enable(named("off"))));
    let (elsewhere, _) = step(other, manage(PluginIntent::OpenPanel(named("off"))));
    let shown = Panel {
        title: "Tally".to_owned(),
        subtitle: None,
        blocks: Vec::new(),
    };
    let (late, _) = step(
        elsewhere,
        answered(
            &picked,
            "tally",
            Question::Command(command("reset")),
            Ok(Answer::Command(Some(shown))),
        ),
    );
    assert_eq!(late.panel, Some(PanelForm::Plugin(named("off"))));
}

fn request() -> Request {
    Request {
        identifier: RequestIdentifier("request".to_owned()),
        asked_at: EpochMilliseconds(0),
        session_identifier: SessionIdentifier("session".to_owned()),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("run the tests"),
            options: vec![PermissionOption {
                identifier: OptionIdentifier("allow".to_owned()),
                name: "Allow".to_owned(),
                kind: PermissionOptionKind::AllowOnce,
                takes_note: false,
            }],
            content: None,
        }),
    }
}

#[test]
fn the_command_bar_lists_each_plugin_that_is_on_after_the_requests() {
    let (open, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    let Mode::Command(bar) = Mode::from(&open) else {
        panic!("the command bar is not open");
    };
    let plugin_groups: Vec<_> = bar
        .groups
        .iter()
        .filter_map(|group| match &group.kind {
            mode::CommandGroupKind::Plugin(description) => Some((
                description.display_name.clone(),
                group
                    .results
                    .iter()
                    .map(|result| result.command.clone())
                    .collect::<Vec<_>>(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        plugin_groups,
        [(
            "Plugin".to_owned(),
            vec![
                crate::command::Command::AskPlugin {
                    plugin: named("tally"),
                    command: command("add"),
                },
                crate::command::Command::AskPlugin {
                    plugin: named("tally"),
                    command: command("reset"),
                },
                crate::command::Command::OpenPluginPanel(named("tally")),
            ],
        )]
    );
    assert!(matches!(
        bar.groups.first().map(|group| &group.kind),
        Some(mode::CommandGroupKind::Plugin(_))
    ));
}

#[test]
fn a_command_of_the_bar_asks_its_plugin_only_when_the_bar_offers_it() {
    let picked = crate::command::Command::AskPlugin {
        plugin: named("tally"),
        command: command("add"),
    };
    let (open, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    let (ran, asked) = step(
        open.clone(),
        Event::IntentReceived(Intent::RunCommand(picked.clone())),
    );
    assert_eq!(
        asked,
        [ask(&ran, "tally", Question::Command(command("add")))]
    );
    assert_eq!(ran.panel, None);

    let (searched, _) = step(
        open,
        Event::IntentReceived(Intent::SearchCommands("quit".to_owned())),
    );
    let (unlisted, asked) = step(
        searched,
        Event::IntentReceived(Intent::RunCommand(picked.clone())),
    );
    assert_eq!(asked, []);
    assert!(matches!(unlisted.panel, Some(PanelForm::Command(_))));

    let (closed, asked) = step(
        with_plugins(),
        Event::IntentReceived(Intent::RunCommand(picked)),
    );
    assert_eq!(asked, []);
    assert_eq!(closed.panel, None);
}

#[test]
fn the_bar_opens_the_panel_of_a_plugin_and_keeps_the_keyboard_for_it() {
    let (open, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    let (opened, asked) = step(
        open,
        Event::IntentReceived(Intent::RunCommand(
            crate::command::Command::OpenPluginPanel(named("tally")),
        )),
    );
    assert_eq!(opened.panel, Some(PanelForm::Plugin(named("tally"))));
    assert!(!opened.has_panel_opened_by_itself);
    assert!(opened.has_panel_opened_from_the_command_bar);
    assert_eq!(asked, [ask(&opened, "tally", Question::Panel)]);
}

#[test]
fn a_plugin_that_is_off_or_still_loading_has_no_group_and_is_not_asked() {
    let (open, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    let Mode::Command(bar) = Mode::from(&open) else {
        panic!("the command bar is not open");
    };
    let listed: Vec<_> = bar.commands().cloned().collect();
    for plugin in ["off", "broken", "silent"] {
        assert!(
            listed
                .iter()
                .all(
                    |command| command.plugin_intent().is_none_or(|intent| match intent {
                        PluginIntent::RunCommand { plugin: listed, .. }
                        | PluginIntent::OpenPanel(listed) => {
                            listed != named(plugin)
                        }
                        _ => true,
                    })
                ),
            "{plugin}"
        );
    }
    let (_, asked) = step(
        open,
        Event::IntentReceived(Intent::RunCommand(crate::command::Command::AskPlugin {
            plugin: named("off"),
            command: command("add"),
        })),
    );
    assert_eq!(asked, []);
}

#[test]
fn a_request_that_arrives_in_the_bar_opens_when_the_panel_it_opened_closes() {
    let (bar_open, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    let (in_the_bar, _) = step(bar_open, Event::RequestRaised(request()));
    let Mode::Command(bar) = Mode::from(&in_the_bar) else {
        panic!("the command bar is not open");
    };
    assert!(matches!(
        bar.groups.get(1).map(|group| &group.kind),
        Some(mode::CommandGroupKind::Plugin(_))
    ));
    let (opened, _) = step(
        in_the_bar,
        Event::IntentReceived(Intent::RunCommand(
            crate::command::Command::OpenPluginPanel(named("tally")),
        )),
    );
    assert_eq!(opened.panel, Some(PanelForm::Plugin(named("tally"))));
    let (closed, _) = step(opened, manage(PluginIntent::ClosePanel));
    assert_eq!(closed.panel, Some(PanelForm::Request));
}

#[test]
fn esc_closes_the_plugin_panel_as_close_does_wherever_it_was_opened_from() {
    let from_nothing = with_plugins();
    let (from_peek, _) = step(with_plugins(), rest_pointer());
    let (from_the_bar, _) = step(
        with_plugins(),
        Event::IntentReceived(Intent::ToggleCommandBar),
    );
    for (origin, state, opening) in [
        (
            "nothing",
            from_nothing,
            manage(PluginIntent::OpenPanel(named("tally"))),
        ),
        (
            "peek",
            from_peek,
            manage(PluginIntent::OpenPanel(named("tally"))),
        ),
        (
            "the command bar",
            from_the_bar,
            Event::IntentReceived(Intent::RunCommand(
                crate::command::Command::OpenPluginPanel(named("tally")),
            )),
        ),
    ] {
        let (opened, _) = step(state, opening);
        assert_eq!(
            opened.panel,
            Some(PanelForm::Plugin(named("tally"))),
            "{origin}"
        );

        assert!(
            Mode::from(&opened).keeps_the_keys_where_the_panel_was(),
            "{origin}"
        );

        let stepped_back = step(opened.clone(), Event::IntentReceived(Intent::StepBack));

        assert_eq!(
            stepped_back,
            step(opened, manage(PluginIntent::ClosePanel)),
            "{origin}"
        );
        assert_eq!(stepped_back.0.panel, None, "{origin}");
    }
}

fn step(state: NotchState, event: Event) -> (NotchState, Vec<PluginTask>) {
    let previous = state.clone();
    let next = reduce(state, event.clone());
    let asked = tasks(&previous, &event, &next);
    (next, asked)
}

fn with_plugins() -> NotchState {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    let everything = Contributions {
        has_indicator: true,
        commands: vec![
            Command {
                identifier: command("add"),
                title: "Add one".to_owned(),
            },
            Command {
                identifier: command("reset"),
                title: "Start again".to_owned(),
            },
        ],
        has_panel: true,
    };
    [
        Event::AgentAnnounced(AgentIdentity {
            identifier: AgentIdentifier("agent".to_owned()),
            display_name: "Agent".to_owned(),
            appearance: AgentAppearance {
                background: color,
                foreground: color,
            },
            logo: None,
        }),
        Event::SessionStarted(Session {
            identifier: SessionIdentifier("session".to_owned()),
            agent_identifier: AgentIdentifier("agent".to_owned()),
            status: SessionStatus::Working,
            title: None,
            branch: None,
            project: None,
            reason: None,
            since: EpochMilliseconds(0),
            turn_began: EpochMilliseconds(0),
            activity: None,
            stages: Vec::new(),
            web_address: None,
            terminal: None,
            context: Vec::new(),
            given_title: None,
            running_subagents: 0,
            changes: None,
            steps: Vec::new(),
            output: Output::default(),
        }),
        Event::PluginReported(PluginReport::Found(
            ["tally", "silent", "off", "broken"]
                .into_iter()
                .map(named)
                .collect(),
        )),
        loaded("tally", everything.clone()),
        loaded("silent", Contributions::default()),
        loaded("off", everything),
        Event::PluginReported(PluginReport::Described {
            identifier: named("broken"),
            outcome: Err(PluginFailure::Exhausted),
        }),
        manage(PluginIntent::Enable(named("tally"))),
        manage(PluginIntent::Enable(named("silent"))),
        manage(PluginIntent::Enable(named("broken"))),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce)
}

fn loaded(name: &str, contributions: Contributions) -> Event {
    Event::PluginReported(PluginReport::Described {
        identifier: named(name),
        outcome: Ok(description(contributions)),
    })
}

fn description(contributions: Contributions) -> PluginDescription {
    PluginDescription {
        contract_version: 1,
        asks_for_alerts: false,
        links: Default::default(),
        display_name: "Plugin".to_owned(),
        logo: None,
        digest: String::new(),
        contributions,
        asks: Access::default(),
        folders: Vec::new(),
        settings: Vec::new(),
        credentials: Vec::new(),
    }
}

fn answered(
    state: &NotchState,
    name: &str,
    question: Question,
    outcome: Result<Answer, PluginFailure>,
) -> Event {
    Event::PluginReported(PluginReport::Answered {
        identifier: named(name),
        generation: state.plugins.generation_of(&named(name)),
        question,
        outcome,
        changes: Default::default(),
    })
}

fn rest_pointer() -> Event {
    Event::IntentReceived(Intent::RestPointer)
}

fn aged(round: u64) -> Event {
    Event::SignalReceived(Signal::IndicatorsAged { round })
}

fn manage(intent: PluginIntent) -> Event {
    Event::IntentReceived(Intent::ManagePlugin(intent))
}

fn run(name: &str, picked: &str) -> Event {
    manage(PluginIntent::RunCommand {
        plugin: named(name),
        command: command(picked),
    })
}

fn ask(state: &NotchState, name: &str, question: Question) -> PluginTask {
    PluginTask::Ask {
        identifier: named(name),
        generation: state.plugins.generation_of(&named(name)),
        question,
        access: Access::default(),
        situation: state.plugins.situation(&named(name)),
    }
}

fn unload(state: &NotchState, name: &str) -> PluginTask {
    PluginTask::Unload {
        identifier: named(name),
        generation: state.plugins.generation_of(&named(name)),
    }
}

fn named(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

fn command(name: &str) -> CommandIdentifier {
    CommandIdentifier(name.to_owned())
}

fn plugin<'state>(state: &'state NotchState, name: &str) -> &'state InstalledPlugin {
    state
        .plugins
        .installed
        .iter()
        .find(|plugin| plugin.identifier == named(name))
        .unwrap()
}

fn panel(button: &str) -> Panel {
    Panel {
        title: "Tally".to_owned(),
        subtitle: None,
        blocks: vec![
            Block::Rows(vec![Row {
                title: "Count".to_owned(),
                subtitle: None,
                value: Some("3".to_owned()),
                status: None,
            }]),
            Block::Buttons(vec![Button {
                label: "Add one".to_owned(),
                command: command(button),
            }]),
        ],
    }
}
