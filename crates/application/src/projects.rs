use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::priority::Priority;
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{
    Output, Session, SessionIdentifier, SessionStatus, Stage, StageStatus,
};
use blossom_domain::time::EpochMilliseconds;

use crate::command::Command;
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{
    CommandBar, CommandGroupKind, CurrentStage, Mode, Panel, Peek, PeekEntry, ProjectRow,
    ShownToast, ToastContent,
};
use crate::project::Project;
use crate::reducer::reduce;
use crate::state::{NotchState, PanelForm, PeekSelection};

#[test]
fn two_sessions_of_one_project_stack_in_one_row_and_one_session_stays_alone() {
    let state = peeking(runs());

    let entries = &peek(&state).listing.agent_groups()[0].entries;
    let [PeekEntry::Project(blossom), PeekEntry::Session(website)] = entries.as_slice() else {
        panic!("one project and one session: {entries:?}");
    };

    assert_eq!(blossom.summary.project, project("blossom"));
    assert_eq!(blossom.summary.session_count, 3);
    assert!(blossom.summary.is_run);
    assert!(!blossom.summary.is_open);
    assert!(blossom.rows.is_empty());
    assert_eq!(website.title.as_deref(), Some("website · deploy"));
    assert_eq!(website.branch.as_deref(), Some("main"));
    assert_eq!(peek(&state).listing.agent_groups()[0].session_count, 4);
}

#[test]
fn a_project_says_its_most_urgent_state() {
    let working = peeking(runs());
    let summary = |state: &NotchState| project_row(state).summary;
    assert_eq!(summary(&working).priority, Priority::Routine);
    assert_eq!(
        summary(&working).stage,
        Some(CurrentStage {
            name: "deploy".to_owned(),
            position: 4,
            count: 4,
        })
    );

    let done = after(working.clone(), [updated("lint", SessionStatus::Completed)]);
    assert_eq!(summary(&done).priority, Priority::Routine);

    let failed = after(
        done,
        [
            updated("test", SessionStatus::Failed),
            updated("ci", SessionStatus::Failed),
        ],
    );
    assert_eq!(summary(&failed).priority, Priority::Failed);
    assert_eq!(summary(&failed).failed_count, 2);
    assert_eq!(summary(&failed).stage, None);

    let asking = after(failed, [Event::RequestRaised(approval("lint"))]);
    assert_eq!(summary(&asking).priority, Priority::NeedsYou);

    let all_done = after(
        working,
        ["ci", "test", "lint"].map(|run| updated(run, SessionStatus::Completed)),
    );
    assert_eq!(summary(&all_done).priority, Priority::Done);
    assert_eq!(summary(&all_done).failed_count, 0);
}

#[test]
fn return_on_the_project_opens_it_in_place_and_the_arrows_walk_its_rows() {
    let state = peeking(runs());
    let on_the_header = after(state, [intent(Intent::SelectNextRow)]);
    assert_eq!(
        on_the_header.peek_selection,
        Some(PeekSelection::Project(project("blossom")))
    );

    let open = after(on_the_header, [intent(Intent::ChooseSelectedRow)]);
    let row = project_row(&open);
    assert!(row.summary.is_open);
    assert!(row.is_selected);
    let titles: Vec<_> = row.rows.iter().map(|row| row.title.clone()).collect();
    assert_eq!(
        titles,
        [
            Some("ci".to_owned()),
            Some("test".to_owned()),
            Some("lint".to_owned())
        ]
    );
    assert_eq!(row.rows[0].branch.as_deref(), Some("main"));

    let walked = after(
        open,
        [
            intent(Intent::SelectNextRow),
            intent(Intent::SelectNextRow),
            intent(Intent::SelectNextRow),
            intent(Intent::SelectNextRow),
        ],
    );
    assert_eq!(walked.peek_selection, Some(session_selection("website")));
    let last_run = after(walked, [intent(Intent::SelectPreviousRow)]);
    assert_eq!(last_run.peek_selection, Some(session_selection("lint")));

    let into_its_detail = after(last_run.clone(), [intent(Intent::ChooseSelectedRow)]);
    assert_eq!(
        into_its_detail.panel,
        Some(PanelForm::Detail(identifier("lint")))
    );

    let back_on_the_header = after(
        last_run,
        [
            intent(Intent::SelectPreviousRow),
            intent(Intent::SelectPreviousRow),
            intent(Intent::SelectPreviousRow),
            intent(Intent::ChooseSelectedRow),
        ],
    );
    assert!(!project_row(&back_on_the_header).summary.is_open);
    assert!(project_row(&back_on_the_header).rows.is_empty());
}

#[test]
fn a_click_on_the_project_toggles_it_and_a_hidden_selection_moves_to_its_header() {
    let open = after(
        peeking(runs()),
        [intent(Intent::ToggleProject(project("blossom")))],
    );
    assert!(project_row(&open).summary.is_open);

    let on_a_run = after(
        open,
        [intent(Intent::SelectNextRow), intent(Intent::SelectNextRow)],
    );
    assert_eq!(on_a_run.peek_selection, Some(session_selection("ci")));

    let closed = after(
        on_a_run,
        [intent(Intent::ToggleProject(project("blossom")))],
    );
    assert!(!project_row(&closed).summary.is_open);
    assert_eq!(
        closed.peek_selection,
        Some(PeekSelection::Project(project("blossom")))
    );

    let alone = after(closed, [intent(Intent::ToggleProject(project("website")))]);
    assert!(alone.open_projects.is_empty());
}

#[test]
fn an_open_project_is_forgotten_when_the_panel_closes_or_the_group_ends() {
    let open = after(
        peeking(runs()),
        [intent(Intent::ToggleProject(project("blossom")))],
    );

    let reopened = after(
        open.clone(),
        [intent(Intent::MovePointerAway), intent(Intent::RestPointer)],
    );
    assert!(!project_row(&reopened).summary.is_open);

    let ended = after(
        open,
        [
            Event::SessionClosed(identifier("test")),
            Event::SessionClosed(identifier("lint")),
        ],
    );
    assert!(ended.open_projects.is_empty());
    assert!(matches!(
        peek(&ended).listing.agent_groups()[0].entries[0],
        PeekEntry::Session(ref row) if row.title.as_deref() == Some("blossom · ci")
    ));
    let grown_again = after(ended, named("again", "ci", "blossom"));
    assert!(!project_row(&grown_again).summary.is_open);
}

#[test]
fn back_from_the_detail_of_a_run_opens_its_project() {
    let found = after(
        runs(),
        [
            intent(Intent::ToggleCommandBar),
            intent(Intent::SearchCommands("test".to_owned())),
            intent(Intent::RunCommand(open_session("test"))),
        ],
    );
    let Mode::Panel(Panel::Detail(detail)) = Mode::from(&found) else {
        panic!("detail is not open");
    };
    assert_eq!(detail.row.title.as_deref(), Some("blossom · test"));

    let back = after(found, [intent(Intent::ShowSessions)]);
    assert!(project_row(&back).summary.is_open);
    assert_eq!(back.peek_selection, Some(session_selection("test")));
}

#[test]
fn a_session_that_names_itself_says_its_project_and_its_title() {
    let state = after(runs(), [updated("ci", SessionStatus::Failed)]);

    let Mode::Toast(ShownToast {
        content: ToastContent::Session { line, .. },
        ..
    }) = Mode::from(&state)
    else {
        panic!("no toast");
    };
    assert_eq!(line.as_deref(), Some("blossom · ci"));
}

#[test]
fn a_session_of_the_bar_says_whether_it_failed_is_done_or_still_works() {
    let failed = after(
        runs(),
        [
            updated("test", SessionStatus::Failed),
            updated("lint", SessionStatus::Completed),
            intent(Intent::ToggleCommandBar),
            intent(Intent::RunCommand(toggle("blossom"))),
        ],
    );

    let priorities: Vec<Option<Priority>> = bar(&failed)
        .groups
        .iter()
        .find(|group| group.kind == CommandGroupKind::Sessions)
        .expect("the sessions are listed")
        .results
        .iter()
        .map(|result| result.priority)
        .collect();

    assert_eq!(
        priorities,
        [
            None,
            Some(Priority::Routine),
            Some(Priority::Failed),
            Some(Priority::Done),
            Some(Priority::Routine),
        ]
    );
}

#[test]
fn the_bar_stacks_the_sessions_of_a_project_until_something_is_typed() {
    let open = after(runs(), [intent(Intent::ToggleCommandBar)]);
    assert_eq!(
        session_commands(&open),
        [toggle("blossom"), open_session("website")]
    );
    let header = &bar(&open).groups[0].results[0];
    assert_eq!(
        header.project.as_ref().map(|summary| summary.session_count),
        Some(3)
    );

    let expanded = after(open, [intent(Intent::RunCommand(toggle("blossom")))]);
    assert_eq!(
        session_commands(&expanded),
        [
            toggle("blossom"),
            open_session("ci"),
            open_session("test"),
            open_session("lint"),
            open_session("website"),
        ]
    );
    let nested = &bar(&expanded).groups[0].results[1];
    assert!(nested.is_in_project);
    assert_eq!(nested.title.as_deref(), Some("ci"));
    assert_eq!(nested.branch.as_deref(), Some("main"));
    assert!(matches!(expanded.panel, Some(PanelForm::Command(_))));

    let walked = after(expanded.clone(), [intent(Intent::SelectNextCommand)]);
    let collapsed = after(walked, [intent(Intent::RunCommand(toggle("blossom")))]);
    assert_eq!(
        session_commands(&collapsed),
        [toggle("blossom"), open_session("website")]
    );

    let searched = after(
        expanded,
        [intent(Intent::SearchCommands("blossom test".to_owned()))],
    );
    assert_eq!(session_commands(&searched), [open_session("test")]);
    let found = &bar(&searched).groups[0].results[0];
    assert_eq!(found.title.as_deref(), Some("blossom · test"));
    assert!(!found.is_in_project);

    let closed = after(
        searched,
        [
            intent(Intent::CloseCommandBar),
            intent(Intent::ToggleCommandBar),
        ],
    );
    assert_eq!(
        session_commands(&closed),
        [toggle("blossom"), open_session("website")]
    );
}

fn runs() -> NotchState {
    let events = [Event::AgentAnnounced(service())]
        .into_iter()
        .chain(named("ci", "ci", "blossom"))
        .chain([stages("ci", 2)])
        .chain(named("test", "test", "blossom"))
        .chain([stages("test", 3)])
        .chain(named("lint", "lint", "blossom"))
        .chain(named("website", "deploy", "website"));
    events.fold(NotchState::default(), reduce)
}

fn peeking(state: NotchState) -> NotchState {
    after(state, [intent(Intent::RestPointer)])
}

fn named(session_identifier: &str, title: &str, project: &str) -> [Event; 4] {
    [
        Event::SessionStarted(session(session_identifier)),
        Event::SessionTitled {
            session_identifier: identifier(session_identifier),
            title: title.to_owned(),
        },
        Event::SessionBranched {
            session_identifier: identifier(session_identifier),
            branch: "main".to_owned(),
        },
        Event::SessionProjectNamed {
            session_identifier: identifier(session_identifier),
            project: project.to_owned(),
        },
    ]
}

fn stages(session_identifier: &str, current: usize) -> Event {
    Event::StagesUpdated {
        session_identifier: identifier(session_identifier),
        stages: ["build", "test", "package", "deploy"]
            .into_iter()
            .enumerate()
            .map(|(index, name)| Stage {
                name: name.to_owned(),
                status: match index.cmp(&current) {
                    std::cmp::Ordering::Less => StageStatus::Completed,
                    std::cmp::Ordering::Equal => StageStatus::Working,
                    std::cmp::Ordering::Greater => StageStatus::Pending,
                },
            })
            .collect(),
    }
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn peek(state: &NotchState) -> Peek {
    let Mode::Panel(Panel::Peek(peek)) = Mode::from(state) else {
        panic!("peek is not open");
    };
    peek
}

fn project_row(state: &NotchState) -> ProjectRow {
    peek(state)
        .listing
        .agent_groups()
        .into_iter()
        .flat_map(|group| group.entries)
        .find_map(|entry| match entry {
            PeekEntry::Project(row) => Some(row),
            PeekEntry::Session(_) => None,
        })
        .expect("a project row")
}

fn bar(state: &NotchState) -> CommandBar {
    let Mode::Command(bar) = Mode::from(state) else {
        panic!("the bar is not open");
    };
    bar
}

fn session_commands(state: &NotchState) -> Vec<Command> {
    bar(state)
        .groups
        .into_iter()
        .filter(|group| group.kind == CommandGroupKind::Sessions)
        .flat_map(|group| group.results)
        .map(|result| result.command)
        .collect()
}

fn toggle(name: &str) -> Command {
    Command::ToggleProject(project(name))
}

fn open_session(session_identifier: &str) -> Command {
    Command::OpenSession(identifier(session_identifier))
}

fn session_selection(session_identifier: &str) -> PeekSelection {
    PeekSelection::Session(identifier(session_identifier))
}

fn project(name: &str) -> Project {
    Project {
        agent_identifier: service().identifier,
        name: name.to_owned(),
    }
}

fn intent(intent: Intent) -> Event {
    Event::IntentReceived(intent)
}

fn updated(session_identifier: &str, status: SessionStatus) -> Event {
    Event::SessionUpdated {
        session_identifier: identifier(session_identifier),
        status,
        reason: None,
        at: EpochMilliseconds(0),
    }
}

fn approval(session_identifier: &str) -> Request {
    Request {
        identifier: RequestIdentifier("approval".to_owned()),
        asked_at: EpochMilliseconds(0),
        session_identifier: identifier(session_identifier),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("Review the deployment"),
            options: vec![PermissionOption {
                identifier: OptionIdentifier("review".to_owned()),
                name: "Review in GitHub".to_owned(),
                kind: PermissionOptionKind::AllowOnce,
                takes_note: false,
            }],
            content: None,
        }),
    }
}

fn service() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier("actions".to_owned()),
        display_name: "GitHub Actions".to_owned(),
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
        agent_identifier: service().identifier,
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
