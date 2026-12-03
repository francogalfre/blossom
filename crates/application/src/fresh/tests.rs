use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::*;
use crate::acting::limits::{MOST_OWNED_SESSIONS, MOST_REMEMBERED_FOLDERS};
use crate::acting::{
    ActingIntent, ActionAnswer, ActionIdentifier, Approval, Capabilities, Folder, Refusal,
    SessionCall, session_calls,
};
use crate::adapter::{Adapter, AdapterIdentifier, StopReason};
use crate::command::Command;
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{CommandBar, Mode, Panel, ShownNewSession};
use crate::preferences::{PeekGrouping, PreferenceChange};
use crate::reducer::reduce;
use crate::state::{NotchState, PanelForm};

const BLOSSOM: &str = "/Users/you/blossom";

#[test]
fn only_an_agent_that_can_start_and_that_the_user_turned_acting_on_for_is_offered() {
    let cannot_start = after(
        running(Capabilities {
            can_start: false,
            can_prompt: true,
            can_cancel: true,
        }),
        [allow()],
    );
    let not_allowed = running(can_start());

    for state in [cannot_start, not_allowed] {
        assert!(!changes::is_offered(&state));
        let bar = after(state, [intent(Intent::ToggleCommandBar)]);
        assert!(!CommandBar::offers(&bar, &Command::NewSession));
        let opened = after(bar, [intent(Intent::RunCommand(Command::NewSession))]);
        assert!(!matches!(opened.panel, Some(PanelForm::NewSession(_))));
    }

    let offered = opened();
    let shown = shown(&offered);
    assert_eq!(shown.agents.len(), 1);
    assert!(shown.agents[0].is_chosen);
    assert_eq!(shown.approval, Approval::AskBeforeEdits);
    assert!(shown.folders.is_empty());
}

#[test]
fn a_new_session_starts_with_what_the_user_chose_and_the_panel_closes_once_it_started() {
    let chosen = after(
        opened(),
        [
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
            choose(NewSessionChoice::Approval(Approval::AskBeforeCommands)),
        ],
    );
    let starting = after(chosen.clone(), [start(BLOSSOM, "Write the tests")]);

    assert_eq!(
        session_calls(&chosen, &starting)
            .into_iter()
            .map(|(_, call)| call)
            .collect::<Vec<_>>(),
        [SessionCall::Start {
            action_identifier: ActionIdentifier(1),
            agent_identifier: "aurora".to_owned(),
            folder: folder(BLOSSOM),
            approval: Approval::AskBeforeCommands,
        }]
    );
    assert!(shown(&starting).is_starting);

    let started = after(
        starting,
        [
            announced("owned", Some("blossom")),
            answered(1, ActionAnswer::Started(session("owned"))),
        ],
    );

    assert!(!matches!(started.panel, Some(PanelForm::NewSession(_))));
    assert_eq!(started.acting.folders, [folder(BLOSSOM)]);
    assert_eq!(
        started.acting.owned.get(&session("owned")),
        Some(&folder(BLOSSOM))
    );
}

#[test]
fn a_refused_start_keeps_the_panel_open_with_what_was_chosen_and_says_why() {
    for refusal in [
        Refusal::UnusableFolder,
        Refusal::Unanswered,
        Refusal::Unable,
    ] {
        let state = after(
            opened(),
            [
                choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
                start(BLOSSOM, "Write the tests"),
                answered(1, ActionAnswer::Refused(refusal)),
            ],
        );

        let shown = shown(&state);
        assert_eq!(shown.refusal, Some(refusal));
        assert!(!shown.is_starting);
        assert!(shown.folders[0].is_chosen);
        assert!(state.acting.folders.is_empty());
    }
}

#[test]
fn an_adapter_that_stops_before_it_answers_leaves_the_panel_open_saying_so() {
    let state = after(
        opened(),
        [
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
            start(BLOSSOM, "Write the tests"),
            Event::AdapterStopped {
                adapter_identifier: adapter(),
                reason: StopReason::Exited,
            },
        ],
    );

    assert_eq!(shown(&state).refusal, Some(Refusal::Lost));
    assert!(shown(&state).agents.is_empty());
}

#[test]
fn past_the_owned_sessions_blossom_may_start_nothing_starts_and_the_panel_says_so() {
    let mut state = allowed();
    for index in 0..MOST_OWNED_SESSIONS {
        let identifier = format!("owned{index}");
        state = after(
            state,
            [
                act(starting(BLOSSOM, "Write the tests")),
                announced(&identifier, None),
                answered(
                    u64::try_from(2 * index + 1).unwrap(),
                    ActionAnswer::Started(session(&identifier)),
                ),
            ],
        );
    }
    let before = after(state, [intent(Intent::ToggleCommandBar), run_new_session()]);
    let refused = after(before.clone(), [start(BLOSSOM, "Write the tests")]);

    assert!(session_calls(&before, &refused).is_empty());
    assert_eq!(shown(&refused).refusal, Some(Refusal::Crowded));
    assert_eq!(
        shown(&refused).folders[0].session_count,
        MOST_OWNED_SESSIONS
    );
}

#[test]
fn a_folder_the_core_cannot_take_is_not_chosen_and_the_panel_says_so() {
    let state = after(
        opened(),
        [
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
            choose(NewSessionChoice::Folder("/".to_owned())),
        ],
    );

    let shown = shown(&state);
    assert_eq!(shown.refusal, Some(Refusal::UnusableFolder));
    assert_eq!(shown.folders.len(), 1);
    assert_eq!(shown.folders[0].path, BLOSSOM);

    let started = after(state, [start("/", "Write the tests")]);
    assert!(started.acting.awaited.is_empty());
}

#[test]
fn remembered_folders_are_the_latest_ones_a_session_started_in_and_can_be_forgotten() {
    let mut state = allowed();
    for index in 0..=MOST_REMEMBERED_FOLDERS {
        let path = format!("/Users/you/project{index}");
        let identifier = format!("owned{index}");
        state = after(
            state,
            [
                act(starting(&path, "Write the tests")),
                announced(&identifier, None),
                answered(
                    u64::try_from(2 * index + 1).unwrap(),
                    ActionAnswer::Started(session(&identifier)),
                ),
                Event::SessionClosed(session(&identifier)),
            ],
        );
    }

    assert_eq!(state.acting.folders.len(), MOST_REMEMBERED_FOLDERS);
    assert_eq!(
        state.acting.folders[0],
        folder(&format!("/Users/you/project{MOST_REMEMBERED_FOLDERS}"))
    );
    assert!(
        !state
            .acting
            .folders
            .contains(&folder("/Users/you/project0"))
    );

    let forgotten = after(
        state,
        [act(ActingIntent::Forget("/Users/you/project3".to_owned()))],
    );
    assert_eq!(forgotten.acting.folders.len(), MOST_REMEMBERED_FOLDERS - 1);
    assert!(
        !forgotten
            .acting
            .folders
            .contains(&folder("/Users/you/project3"))
    );
}

#[test]
fn new_in_peek_chooses_the_folder_of_the_selected_project_only_when_blossom_started_it_there() {
    let state = after(
        allowed(),
        [
            act(starting(BLOSSOM, "Write the tests")),
            announced("owned", Some("blossom")),
            answered(1, ActionAnswer::Started(session("owned"))),
            announced("observed", Some("blossom")),
            announced("elsewhere", Some("website")),
            intent(Intent::ChangePreference(PreferenceChange::PeekGrouping(
                PeekGrouping::Project,
            ))),
            intent(Intent::OpenPeek),
        ],
    );
    assert_eq!(state.panel, Some(PanelForm::Peek));

    for (selected, expected) in [("observed", Some(BLOSSOM)), ("elsewhere", None)] {
        let mut peeking = state.clone();
        while peeking.peek_selection
            != Some(crate::state::PeekSelection::Session(session(selected)))
        {
            peeking = after(peeking, [intent(Intent::SelectNextRow)]);
        }
        let opened = after(peeking, [intent(Intent::OpenNewSession)]);
        let chosen: Vec<String> = shown(&opened)
            .folders
            .into_iter()
            .filter(|offered| offered.is_chosen)
            .map(|offered| offered.path)
            .collect();
        assert_eq!(
            chosen,
            expected.into_iter().map(str::to_owned).collect::<Vec<_>>()
        );
    }
}

#[test]
fn nothing_an_adapter_sends_changes_what_the_user_chose_or_starts_a_session() {
    let chosen = after(
        opened(),
        [
            choose(NewSessionChoice::Agent(AgentIdentifier(
                "1/borealis".to_owned(),
            ))),
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
        ],
    );
    let told = after(
        chosen.clone(),
        [
            announced("other", Some("website")),
            Event::SessionContextChanged {
                session_identifier: session("other"),
                context: vec!["/Users/you/website".to_owned()],
            },
            updated("other", SessionStatus::Completed),
        ],
    );

    assert_eq!(shown(&told), shown(&chosen));
    assert!(told.acting.awaited.is_empty());
    assert_eq!(shown(&told).agents[0].agent.identifier, agent());
    assert!(shown(&told).agents[0].is_chosen);
}

#[test]
fn escape_or_losing_the_keyboard_closes_the_panel() {
    let state = after(opened(), [intent(Intent::StepBack)]);
    assert!(!matches!(state.panel, Some(PanelForm::NewSession(_))));

    let closed = after(opened(), [intent(Intent::CloseNewSession)]);
    assert!(!matches!(closed.panel, Some(PanelForm::NewSession(_))));
}

fn opened() -> NotchState {
    after(
        allowed(),
        [intent(Intent::ToggleCommandBar), run_new_session()],
    )
}

fn run_new_session() -> Event {
    intent(Intent::RunCommand(Command::NewSession))
}

fn shown(state: &NotchState) -> ShownNewSession {
    let Mode::Panel(Panel::NewSession(shown)) = Mode::from(state) else {
        panic!("the new session panel was expected");
    };
    *shown
}

fn allowed() -> NotchState {
    after(running(can_start()), [allow()])
}

fn can_start() -> Capabilities {
    Capabilities {
        can_start: true,
        can_prompt: false,
        can_cancel: false,
    }
}

fn running(capabilities: Capabilities) -> NotchState {
    let state = NotchState {
        adapters: vec![Adapter::new(
            1,
            ConfiguredAdapter {
                source: AdapterSource::Command(AdapterCommand::parse("bun run mock.ts").unwrap()),
                is_enabled: true,
                acting_agents: Vec::new(),
            },
        )],
        minted_adapter_count: 1,
        ..NotchState::default()
    };
    after(
        state,
        [
            Event::AdapterConnected {
                adapter_identifier: adapter(),
                display_name: "Mock".to_owned(),
                agent_identifiers: vec![agent()],
            },
            Event::AgentAnnounced(identity()),
            Event::CapabilitiesDeclared {
                agent_identifier: agent(),
                capabilities,
            },
        ],
    )
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn adapter() -> AdapterIdentifier {
    AdapterIdentifier("1".to_owned())
}

fn agent() -> AgentIdentifier {
    AgentIdentifier("1/aurora".to_owned())
}

fn session(identifier: &str) -> SessionIdentifier {
    SessionIdentifier(format!("1/{identifier}"))
}

fn folder(path: &str) -> Folder {
    Folder::chosen(path).unwrap()
}

fn allow() -> Event {
    act(ActingIntent::Allow {
        agent_identifier: agent(),
        is_allowed: true,
    })
}

fn starting(path: &str, prompt: &str) -> ActingIntent {
    ActingIntent::Start {
        agent_identifier: agent(),
        folder: path.to_owned(),
        approval: Approval::AskBeforeEdits,
        prompt: prompt.to_owned(),
    }
}

fn start(path: &str, prompt: &str) -> Event {
    act(ActingIntent::Start {
        agent_identifier: agent(),
        folder: path.to_owned(),
        approval: Approval::AskBeforeCommands,
        prompt: prompt.to_owned(),
    })
}

fn choose(choice: NewSessionChoice) -> Event {
    intent(Intent::ChooseForNewSession(choice))
}

fn act(intent: ActingIntent) -> Event {
    Event::IntentReceived(Intent::Act(intent))
}

fn intent(intent: Intent) -> Event {
    Event::IntentReceived(intent)
}

fn answered(action_identifier: u64, answer: ActionAnswer) -> Event {
    Event::ActionAnswered {
        action_identifier: ActionIdentifier(action_identifier),
        answer,
    }
}

fn identity() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: agent(),
        display_name: "Aurora Code".to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn announced(identifier: &str, project: Option<&str>) -> Event {
    Event::SessionStarted(Session {
        identifier: session(identifier),
        agent_identifier: agent(),
        status: SessionStatus::Working,
        title: Some(identifier.to_owned()),
        branch: None,
        project: project.map(str::to_owned),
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
    })
}

fn updated(identifier: &str, status: SessionStatus) -> Event {
    Event::SessionUpdated {
        session_identifier: session(identifier),
        status,
        reason: None,
        at: EpochMilliseconds(0),
    }
}
