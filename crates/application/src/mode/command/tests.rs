use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::{CommandBar, CommandGroupKind, CommandResult};
use crate::command::Command;
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel};
use crate::outcome::{Outcome, outcomes};
use crate::preferences::PreferenceChange;
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{NotchState, PanelForm};

#[test]
fn the_bar_opens_on_nothing_with_the_actions_of_blossom() {
    let open = apply([intent(Intent::ToggleCommandBar)]);

    assert_eq!(
        bar(&open),
        CommandBar {
            query: String::new(),
            groups: vec![super::CommandGroup {
                kind: CommandGroupKind::Blossom,
                results: vec![
                    blossom(Command::OpenSettings, None, false),
                    blossom(Command::HideUntilNeeded, None, false),
                    blossom(Command::Quit, None, false),
                ],
            }],
        }
    );
}

#[test]
fn requests_come_first_then_sessions_then_blossom() {
    let open = after(busy(), [intent(Intent::ToggleCommandBar)]);

    assert_eq!(
        kinds(&bar(&open)),
        [
            CommandGroupKind::WaitingForYou,
            CommandGroupKind::Sessions,
            CommandGroupKind::Blossom,
        ]
    );
    assert_eq!(
        commands(&bar(&open)),
        [
            Command::OpenInbox,
            show_request("deploy"),
            show_request("tests"),
            open_session("first"),
            open_session("third"),
            open_session("second"),
            Command::DismissFinishedSessions,
            Command::OpenSettings,
            Command::HideUntilNeeded,
            Command::Quit,
        ]
    );
    assert_eq!(
        bar(&open).groups[0].results[0],
        blossom(Command::OpenInbox, Some(3), false)
    );
    let waiting = &bar(&open).groups[0].results[1];
    assert_eq!(waiting.agent, Some(agent("borealis")));
    assert_eq!(waiting.title, Some("deploy to production".to_owned()));
    let session = &bar(&open).groups[1].results[1];
    assert_eq!(session.agent, Some(agent("aurora")));
    assert_eq!(session.title, Some("Refactor the reducer".to_owned()));
    assert_eq!(
        bar(&open).groups[2].results[0],
        blossom(Command::DismissFinishedSessions, Some(1), false)
    );
}

#[test]
fn every_word_typed_filters_regardless_of_case() {
    let open = after(busy(), [intent(Intent::ToggleCommandBar)]);

    let by_agent = after(open.clone(), [search("BOREALIS")]);
    assert_eq!(
        commands(&bar(&by_agent)),
        [show_request("deploy"), open_session("second")]
    );

    let by_two_words = after(open.clone(), [search("  aurora   refactor ")]);
    assert_eq!(commands(&bar(&by_two_words)), [open_session("third")]);

    let by_description = after(open.clone(), [search("tests")]);
    assert_eq!(commands(&bar(&by_description)), [show_request("tests")]);

    let by_action = after(open.clone(), [search("qui")]);
    assert_eq!(commands(&bar(&by_action)), [Command::Quit]);
    assert_eq!(bar(&by_action).query, "qui");

    let by_nothing = after(open, [search("nothing at all")]);
    assert!(bar(&by_nothing).groups.is_empty());
}

#[test]
fn nothing_is_selected_until_an_arrow_and_the_selection_stops_at_the_ends() {
    let open = after(busy(), [intent(Intent::ToggleCommandBar), search("aurora")]);
    assert_eq!(selected(&open), None);

    let first = after(open.clone(), [intent(Intent::SelectPreviousCommand)]);
    assert_eq!(selected(&first), Some(show_request("tests")));

    let at_the_top = after(first, [intent(Intent::SelectPreviousCommand)]);
    assert_eq!(selected(&at_the_top), Some(show_request("tests")));

    let at_the_bottom = after(
        open,
        [
            intent(Intent::SelectNextCommand),
            intent(Intent::SelectNextCommand),
            intent(Intent::SelectNextCommand),
            intent(Intent::SelectNextCommand),
        ],
    );
    assert_eq!(selected(&at_the_bottom), Some(open_session("third")));
    assert_eq!(
        bar(&at_the_bottom)
            .groups
            .iter()
            .flat_map(|group| &group.results)
            .filter(|result| result.is_selected)
            .count(),
        1
    );
}

#[test]
fn typing_or_a_result_that_leaves_drops_the_selection() {
    let selecting = after(
        busy(),
        [
            intent(Intent::ToggleCommandBar),
            intent(Intent::SelectNextCommand),
            intent(Intent::SelectNextCommand),
            intent(Intent::SelectNextCommand),
        ],
    );
    assert_eq!(selected(&selecting), Some(show_request("tests")));

    let typed = after(selecting.clone(), [search("a")]);
    assert_eq!(selected(&typed), None);

    let withdrawn = after(
        selecting,
        [Event::RequestWithdrawn(RequestIdentifier(
            "tests".to_owned(),
        ))],
    );
    assert_eq!(selected(&withdrawn), None);
}

#[test]
fn running_a_request_shows_it_as_asked_for_and_answering_it_is_the_same() {
    let waiting = busy();
    let running = after(
        waiting.clone(),
        [
            intent(Intent::ToggleCommandBar),
            intent(Intent::RunCommand(show_request("tests"))),
        ],
    );

    let Mode::Panel(Panel::Request(shown)) = Mode::from(&running) else {
        panic!("the request panel is not open");
    };
    assert_eq!(shown.request.identifier.0, "tests");
    assert!(!shown.has_opened_by_itself);
    assert_eq!(running.requests, waiting.requests);

    let answer = intent(Intent::ResolveRequest {
        request_identifier: RequestIdentifier("tests".to_owned()),
        option_identifier: OptionIdentifier("allow".to_owned()),
    });
    let from_the_bar = reduce(running.clone(), answer.clone());
    let seen = waiting.shown_request.clone().unwrap();
    let from_the_panel = after(
        waiting,
        [intent(Intent::ShowNextRequest(seen)), answer.clone()],
    );
    assert_eq!(from_the_bar.requests, from_the_panel.requests);
    assert_eq!(
        outcomes(&running.requests, &answer, &from_the_bar),
        [(
            RequestIdentifier("tests".to_owned()),
            Outcome::Selected(OptionIdentifier("allow".to_owned()))
        )]
    );
}

#[test]
fn running_a_session_opens_its_detail_or_its_request() {
    let open = after(busy(), [intent(Intent::ToggleCommandBar)]);

    let detail = after(
        open.clone(),
        [intent(Intent::RunCommand(open_session("first")))],
    );
    assert_eq!(
        detail.panel,
        Some(PanelForm::Detail(SessionIdentifier("first".to_owned())))
    );
    assert!(!detail.has_panel_opened_by_itself);

    let asking = after(open, [intent(Intent::RunCommand(open_session("second")))]);
    assert_eq!(asking.panel, Some(PanelForm::Request));
    assert_eq!(
        asking.shown_request,
        Some(RequestIdentifier("deploy".to_owned()))
    );
}

#[test]
fn the_actions_of_blossom_close_the_bar() {
    let open = after(busy(), [intent(Intent::ToggleCommandBar)]);

    let dismissed = after(
        open.clone(),
        [intent(Intent::RunCommand(Command::DismissFinishedSessions))],
    );
    assert_eq!(dismissed.panel, None);
    assert!(
        dismissed
            .session(&SessionIdentifier("first".to_owned()))
            .is_none()
    );

    let hidden = after(
        open.clone(),
        [intent(Intent::RunCommand(Command::HideUntilNeeded))],
    );
    assert_eq!(hidden.panel, None);
    assert!(hidden.preferences.hides_until_needed);

    for command in [Command::OpenSettings, Command::Quit] {
        let closed = after(open.clone(), [intent(Intent::RunCommand(command))]);
        assert_eq!(closed.panel, None);
        assert_eq!(closed.sessions, open.sessions);
    }
}

#[test]
fn a_command_that_is_not_offered_does_nothing() {
    let filtered = after(busy(), [intent(Intent::ToggleCommandBar), search("quit")]);

    for command in [
        Command::DismissFinishedSessions,
        show_request("tests"),
        open_session("unknown"),
    ] {
        let unchanged = after(filtered.clone(), [intent(Intent::RunCommand(command))]);
        assert_eq!(unchanged, filtered);
    }

    let closed = after(
        busy(),
        [intent(Intent::RunCommand(Command::DismissFinishedSessions))],
    );
    assert_eq!(closed.sessions, busy().sessions);
}

#[test]
fn the_shortcut_again_or_closing_leaves_the_requests_put_off() {
    let shown = busy();
    assert_eq!(shown.panel, Some(PanelForm::Inbox));

    let open = after(shown, [intent(Intent::ToggleCommandBar)]);
    assert!(matches!(Mode::from(&open), Mode::Command(_)));

    for closing in [Intent::ToggleCommandBar, Intent::CloseCommandBar] {
        let closed = after(open.clone(), [intent(closing)]);
        assert_eq!(closed.panel, None);
        assert_eq!(closed.requests.len(), 2);
    }
}

#[test]
fn a_request_that_arrives_under_the_bar_waits_and_opens_when_it_closes() {
    let open = apply([
        Event::AgentAnnounced(agent("aurora")),
        Event::SessionStarted(session("first", "aurora")),
        intent(Intent::ToggleCommandBar),
        Event::RequestRaised(request("tests", "first", "run the tests")),
    ]);
    assert!(matches!(Mode::from(&open), Mode::Command(_)));
    assert_eq!(commands(&bar(&open))[0], show_request("tests"));

    let closed = after(open, [intent(Intent::CloseCommandBar)]);
    assert_eq!(closed.panel, Some(PanelForm::Request));
    assert!(closed.has_panel_opened_by_itself);
}

#[test]
fn the_pointer_does_not_close_the_bar() {
    let open = after(busy(), [intent(Intent::ToggleCommandBar)]);

    let unchanged = after(
        open.clone(),
        [
            intent(Intent::EngagePointer),
            intent(Intent::RestPointer),
            intent(Intent::MovePointerAway),
            intent(Intent::OpenMenu),
        ],
    );

    assert_eq!(unchanged, open);
}

#[test]
fn the_bar_opens_while_the_notch_is_concealed_and_can_show_it_again() {
    let concealed = apply([
        Event::AgentAnnounced(agent("aurora")),
        Event::SessionStarted(session("first", "aurora")),
        intent(Intent::ChangePreference(
            PreferenceChange::HidesUntilNeeded(true),
        )),
        Event::SignalReceived(Signal::FullScreenChanged { is_in_front: true }),
    ]);
    assert_eq!(Mode::from(&concealed), Mode::Hidden);

    let open = after(concealed, [intent(Intent::ToggleCommandBar)]);
    assert!(
        bar(&open)
            .groups
            .iter()
            .flat_map(|group| &group.results)
            .any(|result| result == &blossom(Command::HideUntilNeeded, None, true))
    );

    let shown = after(
        open.clone(),
        [intent(Intent::RunCommand(Command::HideUntilNeeded))],
    );
    assert!(!shown.preferences.hides_until_needed);
    assert_eq!(Mode::from(&shown), Mode::Hidden);

    let detail = after(open, [intent(Intent::RunCommand(open_session("first")))]);
    assert!(matches!(
        Mode::from(&detail),
        Mode::Panel(Panel::Detail(shown)) if shown.row.identifier.0 == "first"
    ));

    let back = after(detail.clone(), [intent(Intent::ShowSessions)]);
    assert!(matches!(Mode::from(&back), Mode::Panel(Panel::Peek(_))));

    let closed = after(detail, [intent(Intent::MovePointerAway)]);
    assert_eq!(Mode::from(&closed), Mode::Hidden);
}

#[test]
fn the_bar_takes_the_place_of_peek_detail_and_the_menu() {
    let peeking = apply([
        Event::AgentAnnounced(agent("aurora")),
        Event::SessionStarted(session("first", "aurora")),
        intent(Intent::RestPointer),
    ]);
    let opened = after(
        peeking.clone(),
        [intent(Intent::OpenSession(SessionIdentifier(
            "first".to_owned(),
        )))],
    );
    let menu = after(peeking.clone(), [intent(Intent::OpenMenu)]);
    assert_eq!(
        opened.panel,
        Some(PanelForm::Detail(SessionIdentifier("first".to_owned())))
    );
    assert_eq!(menu.panel, Some(PanelForm::Menu));

    for state in [peeking, opened, menu] {
        let open = after(state, [intent(Intent::ToggleCommandBar)]);
        assert!(matches!(Mode::from(&open), Mode::Command(_)));

        let closed = after(open, [intent(Intent::CloseCommandBar)]);
        assert_eq!(closed.panel, None);
    }
}

#[test]
fn a_selected_session_that_leaves_drops_the_selection() {
    let selecting = after(
        busy(),
        [
            intent(Intent::ToggleCommandBar),
            search("aurora"),
            intent(Intent::SelectNextCommand),
            intent(Intent::SelectNextCommand),
        ],
    );
    assert_eq!(selected(&selecting), Some(open_session("first")));

    let closed = after(
        selecting,
        [Event::SessionClosed(SessionIdentifier("first".to_owned()))],
    );
    assert_eq!(selected(&closed), None);
    assert_eq!(
        commands(&bar(&closed)),
        [show_request("tests"), open_session("third")]
    );
}

fn busy() -> NotchState {
    apply([
        Event::AgentAnnounced(agent("aurora")),
        Event::AgentAnnounced(agent("borealis")),
        Event::SessionStarted(session("first", "aurora")),
        Event::SessionStarted(session("second", "borealis")),
        Event::SessionStarted(session("third", "aurora")),
        Event::SessionTitled {
            session_identifier: SessionIdentifier("third".to_owned()),
            title: "Refactor the reducer".to_owned(),
        },
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Completed,
            reason: None,
            at: EpochMilliseconds(0),
        },
        Event::RequestRaised(request("deploy", "second", "deploy to production")),
        Event::RequestRaised(request("tests", "third", "run the tests")),
    ])
}

fn bar(state: &NotchState) -> CommandBar {
    match Mode::from(state) {
        Mode::Command(bar) => bar,
        mode => panic!("the command bar is not open: {mode:?}"),
    }
}

fn kinds(bar: &CommandBar) -> Vec<CommandGroupKind> {
    bar.groups.iter().map(|group| group.kind.clone()).collect()
}

fn commands(bar: &CommandBar) -> Vec<Command> {
    bar.commands().cloned().collect()
}

fn selected(state: &NotchState) -> Option<Command> {
    match &state.panel {
        Some(PanelForm::Command(search)) => search.selected.clone(),
        _ => None,
    }
}

fn blossom(command: Command, count: Option<usize>, is_on: bool) -> CommandResult {
    CommandResult {
        command,
        agent: None,
        title: None,
        branch: None,
        project: None,
        is_in_project: false,
        priority: None,
        count,
        is_on,
        is_selected: false,
    }
}

fn show_request(identifier: &str) -> Command {
    Command::ShowRequest(RequestIdentifier(identifier.to_owned()))
}

fn open_session(identifier: &str) -> Command {
    Command::OpenSession(SessionIdentifier(identifier.to_owned()))
}

fn search(query: &str) -> Event {
    intent(Intent::SearchCommands(query.to_owned()))
}

fn intent(intent: Intent) -> Event {
    Event::IntentReceived(intent)
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    after(NotchState::default(), events)
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn agent(identifier: &str) -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier(identifier.to_owned()),
        display_name: identifier.to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn session(identifier: &str, agent_identifier: &str) -> Session {
    Session {
        identifier: SessionIdentifier(identifier.to_owned()),
        agent_identifier: AgentIdentifier(agent_identifier.to_owned()),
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
    }
}

fn request(identifier: &str, session_identifier: &str, description: &str) -> Request {
    Request {
        identifier: RequestIdentifier(identifier.to_owned()),
        asked_at: EpochMilliseconds(0),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read(description),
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
