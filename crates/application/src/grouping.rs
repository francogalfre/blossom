use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel, Peek, PeekListing, PeekProject};
use crate::preferences::{PeekGrouping, PreferenceChange};
use crate::project::{Project, ProjectName};
use crate::reducer::reduce;
use crate::state::{NotchState, PanelForm, PeekSelection};

#[test]
fn by_project_what_needs_you_comes_first_and_sessions_without_a_project_come_last() {
    let state = peeking(by_project(sessions()));

    let names: Vec<ProjectName> = projects(&state)
        .into_iter()
        .map(|project| project.name)
        .collect();
    assert_eq!(
        names,
        [
            known("blossom"),
            known("website"),
            known("api"),
            ProjectName::Unknown
        ]
    );
    assert_eq!(peek(&state).session_count, 7);

    let blossom = &projects(&state)[0];
    let members: Vec<(&str, Option<&str>, Option<&str>)> = blossom
        .members
        .iter()
        .map(|member| {
            (
                member.agent.identifier.0.as_str(),
                member.row.title.as_deref(),
                member.row.branch.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        members,
        [
            ("borealis", Some("Fix the flaky notch tests"), None),
            ("aurora", Some("Refactor the reducer"), None),
            ("actions", Some("ci"), Some("macos/shape")),
        ]
    );
    assert_eq!(blossom.branch.as_deref(), Some("main"));
    assert_eq!(blossom.session_count, 3);
    assert!(!blossom.is_folded);

    let website = &projects(&state)[1];
    let failed_first: Vec<&str> = website
        .members
        .iter()
        .map(|member| member.row.identifier.0.as_str())
        .collect();
    assert_eq!(failed_first, ["deploy", "pricing"]);
}

#[test]
fn a_project_with_nothing_alive_is_one_folded_row_that_return_opens_and_closes() {
    let state = peeking(by_project(sessions()));
    let api = &projects(&state)[2];
    assert!(api.is_folded);
    assert!(!api.is_open);
    assert!(api.members.is_empty());
    assert_eq!(api.session_count, 1);
    assert_eq!(api.finished_at, Some(EpochMilliseconds(9)));

    let on_api = after(
        state,
        [Intent::SelectPreviousRow, Intent::SelectPreviousRow],
    );
    assert_eq!(
        on_api.peek_selection,
        Some(PeekSelection::Folded(known("api")))
    );

    let open = after(on_api, [Intent::ChooseSelectedRow]);
    assert!(projects(&open)[2].is_open);
    assert!(projects(&open)[2].is_selected);
    assert_eq!(projects(&open)[2].members.len(), 1);

    let walked = after(open.clone(), [Intent::SelectNextRow]);
    assert_eq!(walked.peek_selection, Some(selected_session("archive")));

    let closed = after(walked, [Intent::ToggleFoldedProject(known("api"))]);
    assert!(projects(&closed)[2].members.is_empty());
    assert_eq!(
        closed.peek_selection,
        Some(PeekSelection::Folded(known("api")))
    );

    let alive = after(open, [Intent::ToggleFoldedProject(known("website"))]);
    assert_eq!(alive.unfolded_projects, [known("api")]);

    let reopened = after(after(closed, [Intent::ClosePeek]), [Intent::OpenPeek]);
    assert!(reopened.unfolded_projects.is_empty());
}

#[test]
fn the_arrows_walk_the_rows_and_folded_headers_of_every_project_in_order() {
    let state = peeking(by_project(sessions()));
    let order: Vec<PeekSelection> = peek(&state)
        .selections()
        .into_iter()
        .map(|(selection, _)| selection)
        .collect();
    assert_eq!(
        order,
        [
            selected_session("flaky"),
            selected_session("reducer"),
            selected_session("ci"),
            selected_session("deploy"),
            selected_session("pricing"),
            PeekSelection::Folded(known("api")),
            selected_session("notes"),
        ]
    );

    let walked = after(state, std::iter::repeat_n(Intent::SelectNextRow, 9));
    assert_eq!(walked.peek_selection, Some(selected_session("notes")));
}

#[test]
fn the_grouping_is_a_preference_and_a_selection_follows_it_when_it_can() {
    let by_agent = after(peeking(sessions()), [Intent::SelectNextRow]);
    let Mode::Panel(Panel::Peek(Peek {
        listing: PeekListing::Agents(_),
        ..
    })) = Mode::from(&by_agent)
    else {
        panic!("peek starts grouped by agent");
    };
    assert_eq!(by_agent.peek_selection, Some(selected_session("archive")));

    let switched = by_project(by_agent);
    assert_eq!(switched.preferences.peek_grouping, PeekGrouping::Project);
    assert_eq!(switched.panel, Some(PanelForm::Peek));
    assert_eq!(
        switched.peek_selection,
        Some(PeekSelection::Folded(known("api")))
    );

    let on_a_project_row = after(peeking(two_runs()), [Intent::SelectNextRow]);
    assert_eq!(
        on_a_project_row.peek_selection,
        Some(PeekSelection::Project(Project {
            agent_identifier: agent("actions").identifier,
            name: "blossom".to_owned(),
        }))
    );
    assert_eq!(by_project(on_a_project_row).peek_selection, None);
}

#[test]
fn a_run_belongs_to_the_project_of_its_repository() {
    let state = peeking(by_project(two_runs()));
    let [blossom] = projects(&state).try_into().expect("one project");
    assert_eq!(blossom.name, known("blossom"));
    assert_eq!(blossom.members.len(), 2);
    assert!(
        blossom
            .members
            .iter()
            .all(|member| member.agent.identifier == agent("actions").identifier)
    );
}

fn sessions() -> NotchState {
    let events = ["aurora", "borealis", "actions"]
        .map(|name| Event::AgentAnnounced(agent(name)))
        .into_iter()
        .chain(started(
            "archive",
            "aurora",
            "Clean the old routes",
            Some("api"),
            "main",
        ))
        .chain([updated("archive", SessionStatus::Completed, 9)])
        .chain(started(
            "pricing",
            "aurora",
            "Update the pricing page",
            Some("website"),
            "main",
        ))
        .chain([updated("pricing", SessionStatus::Completed, 3)])
        .chain(started("notes", "aurora", "Sort the notes", None, "main"))
        .chain(started(
            "reducer",
            "aurora",
            "Refactor the reducer",
            Some("blossom"),
            "main",
        ))
        .chain(started(
            "ci",
            "actions",
            "ci",
            Some("blossom"),
            "macos/shape",
        ))
        .chain(started(
            "deploy",
            "actions",
            "Deploy",
            Some("website"),
            "main",
        ))
        .chain([updated("deploy", SessionStatus::Failed, 4)])
        .chain(started(
            "flaky",
            "borealis",
            "Fix the flaky notch tests",
            Some("blossom"),
            "main",
        ))
        .chain([updated("flaky", SessionStatus::Waiting, 5)]);
    NotchState {
        toasts: Vec::new(),
        ..events.fold(NotchState::default(), reduce)
    }
}

fn two_runs() -> NotchState {
    [Event::AgentAnnounced(agent("actions"))]
        .into_iter()
        .chain(started("ci", "actions", "ci", Some("blossom"), "main"))
        .chain(started("lint", "actions", "lint", Some("blossom"), "main"))
        .fold(NotchState::default(), reduce)
}

fn started(
    session_identifier: &str,
    agent_name: &str,
    title: &str,
    project: Option<&str>,
    branch: &str,
) -> Vec<Event> {
    let mut events = vec![
        Event::SessionStarted(session(session_identifier, agent_name)),
        Event::SessionTitled {
            session_identifier: identifier(session_identifier),
            title: title.to_owned(),
        },
        Event::SessionBranched {
            session_identifier: identifier(session_identifier),
            branch: branch.to_owned(),
        },
    ];
    events.extend(project.map(|project| Event::SessionProjectNamed {
        session_identifier: identifier(session_identifier),
        project: project.to_owned(),
    }));
    events
}

fn by_project(state: NotchState) -> NotchState {
    after(
        state,
        [Intent::ChangePreference(PreferenceChange::PeekGrouping(
            PeekGrouping::Project,
        ))],
    )
}

fn peeking(state: NotchState) -> NotchState {
    after(state, [Intent::RestPointer])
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

fn projects(state: &NotchState) -> Vec<PeekProject> {
    peek(state).listing.projects()
}

fn known(name: &str) -> ProjectName {
    ProjectName::Known(name.to_owned())
}

fn selected_session(session_identifier: &str) -> PeekSelection {
    PeekSelection::Session(identifier(session_identifier))
}

fn updated(session_identifier: &str, status: SessionStatus, at: u64) -> Event {
    Event::SessionUpdated {
        session_identifier: identifier(session_identifier),
        status,
        reason: None,
        at: EpochMilliseconds(at),
    }
}

fn agent(name: &str) -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier(name.to_owned()),
        display_name: name.to_owned(),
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

fn session(session_identifier: &str, agent_name: &str) -> Session {
    Session {
        identifier: identifier(session_identifier),
        agent_identifier: agent(agent_name).identifier,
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
