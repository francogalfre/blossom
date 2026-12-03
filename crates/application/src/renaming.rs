use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel, Peek, ShownRenaming};
use crate::preferences::{PeekGrouping, PreferenceChange};
use crate::reducer::reduce;
use crate::state::{NotchState, PanelForm, PeekSelection, Renaming};

#[test]
fn the_selected_row_is_renamed_and_the_given_title_wins_over_the_adapter() {
    let renaming = after(selected(), [Intent::BeginRenaming]);
    assert_eq!(
        peek(&renaming).renaming,
        Some(ShownRenaming {
            session_identifier: identifier("reducer"),
            title: "Refactor the reducer".to_owned(),
        })
    );
    assert!(!peek(&renaming).has_opened_by_itself);

    let renamed = after(renaming, [rename("reducer", "  Release\n\tchecks\u{7} ")]);
    assert_eq!(renamed.renaming, None);
    assert_eq!(renamed.panel, Some(PanelForm::Peek));
    assert_eq!(
        name_of(&renamed).as_deref(),
        Some("blossom · Release checks")
    );

    let retitled = [Event::SessionTitled {
        session_identifier: identifier("reducer"),
        title: "Something else".to_owned(),
    }]
    .into_iter()
    .fold(renamed, reduce);
    assert_eq!(
        name_of(&retitled).as_deref(),
        Some("blossom · Release checks")
    );

    let cleared = after(retitled, [Intent::BeginRenaming, rename("reducer", " \n ")]);
    assert_eq!(
        name_of(&cleared).as_deref(),
        Some("blossom · Something else")
    );
}

#[test]
fn a_given_title_is_one_line_of_sixty_characters_at_most() {
    let renamed = after(
        selected(),
        [Intent::BeginRenaming, rename("reducer", &"a".repeat(80))],
    );
    let session = renamed
        .session(&identifier("reducer"))
        .expect("the session");
    let given = session.given_title.clone().unwrap_or_default();
    assert_eq!(given.chars().count(), 60);
    assert!(given.ends_with('…'));
}

#[test]
fn escape_cancels_the_name_and_keeps_peek_open() {
    let cancelled = after(selected(), [Intent::BeginRenaming, Intent::StepBack]);

    assert_eq!(cancelled.renaming, None);
    assert_eq!(cancelled.panel, Some(PanelForm::Peek));
    assert_eq!(
        name_of(&cancelled).as_deref(),
        Some("blossom · Refactor the reducer")
    );
}

#[test]
fn while_a_name_is_typed_the_arrows_and_return_do_nothing() {
    let renaming = after(selected(), [Intent::BeginRenaming]);
    let pressed = after(
        renaming.clone(),
        [
            Intent::SelectNextRow,
            Intent::SelectPreviousRow,
            Intent::ChooseSelectedRow,
        ],
    );

    assert_eq!(pressed, renaming);
}

#[test]
fn the_pointer_that_leaves_while_a_name_is_typed_closes_peek_once_the_name_is_done() {
    let left = after(selected(), [Intent::BeginRenaming, Intent::MovePointerAway]);
    assert_eq!(left.panel, Some(PanelForm::Peek));
    assert_eq!(
        left.renaming,
        Some(Renaming {
            session_identifier: identifier("reducer"),
            has_pointer_left: true,
        })
    );

    let saved = after(left.clone(), [rename("reducer", "Release checks")]);
    assert_eq!(saved.panel, None);
    assert_eq!(name_of(&saved).as_deref(), Some("blossom · Release checks"));

    let cancelled = after(left.clone(), [Intent::StepBack]);
    assert_eq!(cancelled.panel, None);

    let back = after(
        left,
        [Intent::EngagePointer, rename("reducer", "Release checks")],
    );
    assert_eq!(back.panel, Some(PanelForm::Peek));
}

#[test]
fn renaming_works_grouped_by_project_and_ends_when_its_session_leaves() {
    let by_project = after(
        selected(),
        [
            Intent::ChangePreference(PreferenceChange::PeekGrouping(PeekGrouping::Project)),
            Intent::BeginRenaming,
        ],
    );
    assert!(peek(&by_project).renaming.is_some());

    let renamed = after(by_project.clone(), [rename("reducer", "Release checks")]);
    assert_eq!(
        name_of(&renamed).as_deref(),
        Some("blossom · Release checks")
    );

    let closed = [Event::SessionClosed(identifier("reducer"))]
        .into_iter()
        .fold(by_project, reduce);
    assert_eq!(closed.renaming, None);
}

#[test]
fn a_name_is_only_taken_for_the_session_being_renamed() {
    let ignored = after(selected(), [rename("reducer", "Release checks")]);

    assert_eq!(
        name_of(&ignored).as_deref(),
        Some("blossom · Refactor the reducer")
    );
}

fn selected() -> NotchState {
    let events = [
        Event::AgentAnnounced(agent()),
        Event::SessionStarted(session("reducer")),
        Event::SessionTitled {
            session_identifier: identifier("reducer"),
            title: "Refactor the reducer".to_owned(),
        },
        Event::SessionProjectNamed {
            session_identifier: identifier("reducer"),
            project: "blossom".to_owned(),
        },
        Event::SessionStarted(session("notes")),
    ];
    let state = events.into_iter().fold(NotchState::default(), reduce);
    let selected = after(state, [Intent::RestPointer, Intent::SelectNextRow]);
    assert_eq!(
        selected.peek_selection,
        Some(PeekSelection::Session(identifier("reducer")))
    );
    selected
}

fn rename(session_identifier: &str, title: &str) -> Intent {
    Intent::RenameSession {
        session_identifier: identifier(session_identifier),
        title: title.to_owned(),
    }
}

fn after(state: NotchState, intents: impl IntoIterator<Item = Intent>) -> NotchState {
    intents
        .into_iter()
        .map(Event::IntentReceived)
        .fold(state, reduce)
}

fn peek(state: &NotchState) -> Peek {
    let Mode::Panel(Panel::Peek(peek)) = Mode::from(state) else {
        panic!("peek is not open");
    };
    peek
}

fn name_of(state: &NotchState) -> Option<String> {
    state
        .session(&identifier("reducer"))
        .and_then(Session::name)
}

fn agent() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier("aurora".to_owned()),
        display_name: "Aurora Code".to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn identifier(session_identifier: &str) -> SessionIdentifier {
    SessionIdentifier(session_identifier.to_owned())
}

fn session(session_identifier: &str) -> Session {
    Session {
        identifier: identifier(session_identifier),
        agent_identifier: agent().identifier,
        status: SessionStatus::Working,
        title: None,
        given_title: None,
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
        running_subagents: 0,
        changes: None,
        steps: Vec::new(),
        output: Output::default(),
    }
}
