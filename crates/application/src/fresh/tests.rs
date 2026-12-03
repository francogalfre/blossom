use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::*;
use crate::acting::limits::{MOST_OWNED_SESSIONS, MOST_REMEMBERED_FOLDERS};
use crate::acting::{
    ActingIntent, ActionAnswer, ActionIdentifier, Approval, Capabilities, Folder, Refusal,
    SessionCall, session_calls,
};
use crate::adapter::owned_by;
use crate::adapter::{Adapter, AdapterIdentifier, StopReason};
use crate::command::Command;
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{CommandBar, Mode, Panel, SessionDetail, ShownNewSession};
use crate::preferences::{PeekGrouping, PreferenceChange};
use crate::reducer::reduce;
use crate::state::{NotchState, PanelForm};
use crate::worktree::{
    FolderInspection, GitFault, Keeping, MadeWorktree, RemovedWorktree, WorktreeBase,
    WorktreeCheck, WorktreeFailure, WorktreeName, WorktreeOrder, WorktreeReport, WorktreeState,
    WorktreeTask, worktree_tasks,
};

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

#[test]
fn a_new_worktree_is_offered_only_for_a_folder_inspected_as_a_repository_that_can_take_one() {
    let chosen = after(
        opened(),
        [choose(NewSessionChoice::Folder(BLOSSOM.to_owned()))],
    );

    assert_eq!(
        worktree_tasks(&opened(), &chosen),
        [WorktreeTask::Inspect(folder(BLOSSOM))]
    );
    assert_eq!(shown(&chosen).inspection, None);
    let early = after(chosen.clone(), [choose_a_new_worktree()]);
    assert_eq!(shown(&early).work_place, WorkPlace::Folder);

    for inspection in [
        FolderInspection::NotARepository,
        FolderInspection::Bare,
        FolderInspection::Unborn,
        FolderInspection::Midway,
        FolderInspection::Unreadable(GitFault::Missing),
    ] {
        let unoffered = after(
            chosen.clone(),
            [
                inspected(BLOSSOM, inspection.clone()),
                choose_a_new_worktree(),
            ],
        );
        assert_eq!(shown(&unoffered).work_place, WorkPlace::Folder);
        assert_eq!(shown(&unoffered).worktree_place, None);
        assert_eq!(shown(&unoffered).inspection, Some(inspection));
    }

    let offered = after(
        chosen,
        [
            inspected(BLOSSOM, offered_base("")),
            choose_a_new_worktree(),
        ],
    );
    assert_eq!(shown(&offered).work_place, WorkPlace::NewWorktree);
    assert_eq!(
        shown(&offered).worktree_place.as_deref(),
        Some("/Users/you/blossom.worktrees")
    );

    let elsewhere = after(
        offered,
        [
            choose(NewSessionChoice::Folder("/Users/you/website".to_owned())),
            inspected(BLOSSOM, offered_base("")),
        ],
    );
    assert_eq!(shown(&elsewhere).work_place, WorkPlace::Folder);
    assert_eq!(shown(&elsewhere).inspection, None);
}

#[test]
fn a_start_in_a_new_worktree_makes_it_first_and_then_starts_the_agent_below_it() {
    let web = format!("{BLOSSOM}/apps/web");
    let chosen = after(
        opened(),
        [
            choose(NewSessionChoice::Folder(web.clone())),
            inspected(&web, offered_base("apps/web/")),
            choose_a_new_worktree(),
        ],
    );
    let making = after(
        chosen.clone(),
        [start(&web, "Fix the flaky notch tests, please")],
    );

    assert!(session_calls(&chosen, &making).is_empty());
    let order = WorktreeOrder {
        folder: folder(&web),
        repository: folder(BLOSSOM),
        commit: COMMIT.to_owned(),
        name: WorktreeName::of("fix the flaky notch tests").unwrap(),
        is_typed: false,
    };
    assert_eq!(
        worktree_tasks(&chosen, &making),
        [WorktreeTask::Make(order.clone())]
    );
    assert!(shown(&making).is_starting && shown(&making).is_making_a_worktree);
    let ignored = after(
        making.clone(),
        [choose(NewSessionChoice::Folder(BLOSSOM.to_owned()))],
    );
    assert_eq!(shown(&ignored).inspection, shown(&making).inspection);

    let worktree = "/Users/you/blossom.worktrees/fix-the-flaky-notch-tests";
    let made = after(making.clone(), [made_for(&web, Ok(made_at(worktree)))]);
    assert_eq!(
        session_calls(&making, &made)
            .into_iter()
            .map(|(_, call)| call)
            .collect::<Vec<_>>(),
        [SessionCall::Start {
            action_identifier: ActionIdentifier(1),
            agent_identifier: "aurora".to_owned(),
            folder: folder(&format!("{worktree}/apps/web")),
            approval: Approval::AskBeforeCommands,
        }]
    );
    assert_eq!(made.worktrees.made, [made_at(worktree)]);
    assert!(!shown(&made).is_making_a_worktree);

    let started = after(
        made,
        [
            announced("owned", Some("blossom")),
            answered(1, ActionAnswer::Started(session("owned"))),
        ],
    );
    assert!(started.acting.folders.is_empty());
    let detail = SessionDetail::project(&started, &session("owned")).unwrap();
    assert_eq!(detail.worktree.as_deref(), Some(worktree));
}

#[test]
fn a_typed_name_is_made_plain_and_what_fails_keeps_the_panel_with_what_was_chosen() {
    let chosen = after(
        opened(),
        [
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
            inspected(BLOSSOM, offered_base("")),
            choose_a_new_worktree(),
        ],
    );
    let typed = after(chosen.clone(), [start_named("--force -b main", "Fix it")]);
    let Some(PanelForm::NewSession(form)) = &typed.panel else {
        panic!("the new session panel was expected");
    };
    let order = &form.making.as_ref().unwrap().order;
    assert_eq!(order.name.text(), "force-b-main");
    assert!(order.is_typed);

    let refused = after(
        typed,
        [made_for(
            BLOSSOM,
            Err(WorktreeFailure::BranchTaken(
                "blossom/force-b-main".to_owned(),
            )),
        )],
    );
    assert_eq!(
        shown(&refused).worktree_failure,
        Some(WorktreeFailure::BranchTaken(
            "blossom/force-b-main".to_owned()
        ))
    );
    assert!(!shown(&refused).is_starting);
    assert_eq!(shown(&refused).work_place, WorkPlace::NewWorktree);
    assert!(refused.worktrees.made.is_empty());

    let unnamed = after(chosen.clone(), [start_named("日本語", "Fix it")]);
    assert_eq!(
        shown(&unnamed).worktree_failure,
        Some(WorktreeFailure::Unnamed)
    );
    assert!(worktree_tasks(&chosen, &unnamed).is_empty());
}

#[test]
fn the_folder_of_a_session_blossom_started_that_still_works_opens_on_a_new_worktree() {
    let working = after(
        opened(),
        [
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
            start(BLOSSOM, "Write the tests"),
            announced("owned", Some("blossom")),
            answered(1, ActionAnswer::Started(session("owned"))),
            intent(Intent::ToggleCommandBar),
            run_new_session(),
            choose(NewSessionChoice::Folder(BLOSSOM.to_owned())),
            inspected(BLOSSOM, offered_base("")),
        ],
    );

    assert_eq!(shown(&working).work_place, WorkPlace::NewWorktree);
}

#[test]
fn a_made_worktree_is_checked_when_the_panel_opens_and_removed_only_when_nothing_would_be_lost() {
    let worktree = "/Users/you/blossom.worktrees/fix-tests";
    let closed = NotchState {
        worktrees: WorktreeState {
            made: vec![made_at(worktree)],
            ..WorktreeState::default()
        },
        ..allowed()
    };
    let open = after(
        closed.clone(),
        [intent(Intent::ToggleCommandBar), run_new_session()],
    );
    assert_eq!(
        worktree_tasks(&closed, &open),
        [WorktreeTask::Check(made_at(worktree))]
    );
    assert!(worktree_tasks(&open, &after(open.clone(), [remove(worktree)])).is_empty());

    for keeping in [
        Keeping::Changes,
        Keeping::Stash,
        Keeping::Commits(2),
        Keeping::Locked,
    ] {
        let kept = after(
            open.clone(),
            [checked(worktree, WorktreeCheck::Kept(keeping))],
        );
        let asked = after(kept.clone(), [remove(worktree)]);
        assert!(worktree_tasks(&kept, &asked).is_empty());
        assert_eq!(shown(&asked).made[0].check, WorktreeCheck::Kept(keeping));
    }

    let removable = after(open.clone(), [checked(worktree, WorktreeCheck::Removable)]);
    let removing = after(removable.clone(), [remove(worktree)]);
    assert_eq!(
        worktree_tasks(&removable, &removing),
        [WorktreeTask::Remove(made_at(worktree))]
    );
    let kept_after_all = after(
        removing.clone(),
        [checked(worktree, WorktreeCheck::Kept(Keeping::Changes))],
    );
    assert_eq!(kept_after_all.worktrees.made, [made_at(worktree)]);

    let removed = after(
        removing,
        [Event::WorktreeReported(WorktreeReport::Removed {
            folder: folder(worktree),
            is_branch_kept: true,
        })],
    );
    assert!(removed.worktrees.made.is_empty());
    assert_eq!(
        shown(&removed).removed,
        Some(RemovedWorktree {
            name: WorktreeName::of("fix tests").unwrap(),
            is_branch_kept: true,
        })
    );

    let gone = after(
        open,
        [Event::WorktreeReported(WorktreeReport::Gone(folder(
            worktree,
        )))],
    );
    assert!(gone.worktrees.made.is_empty());

    let reopened = after(
        removable,
        [
            intent(Intent::StepBack),
            intent(Intent::ToggleCommandBar),
            run_new_session(),
        ],
    );
    assert_eq!(shown(&reopened).made[0].check, WorktreeCheck::Checking);
}

#[test]
fn a_worktree_a_working_session_blossom_started_runs_in_is_not_removed() {
    let worktree = "/Users/you/blossom.worktrees/fix-tests";
    let working = after(
        NotchState {
            worktrees: WorktreeState {
                made: vec![made_at(worktree)],
                ..WorktreeState::default()
            },
            ..allowed()
        },
        [
            intent(Intent::ToggleCommandBar),
            run_new_session(),
            choose(NewSessionChoice::Folder(worktree.to_owned())),
            start(worktree, "Write the tests"),
            announced("owned", Some("blossom")),
            answered(1, ActionAnswer::Started(session("owned"))),
            intent(Intent::ToggleCommandBar),
            run_new_session(),
            checked(worktree, WorktreeCheck::Removable),
        ],
    );
    let asked = after(working.clone(), [remove(worktree)]);

    assert!(shown(&asked).made[0].is_in_use);
    assert!(worktree_tasks(&working, &asked).is_empty());
    assert!(working.acting.folders.is_empty());
}

#[test]
fn no_adapter_can_report_a_worktree() {
    let report = Event::WorktreeReported(WorktreeReport::Gone(folder(BLOSSOM)));

    assert_eq!(owned_by(&adapter(), report), None);
}

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn offered_base(within: &str) -> FolderInspection {
    FolderInspection::Offered(WorktreeBase {
        repository: folder(BLOSSOM),
        within: within.to_owned(),
        commit: COMMIT.to_owned(),
        branch: Some("main".to_owned()),
        has_changes: true,
        has_submodules: false,
    })
}

fn made_at(path: &str) -> MadeWorktree {
    MadeWorktree {
        folder: folder(path),
        name: WorktreeName::of(path.rsplit('/').next().unwrap()).unwrap(),
        repository: folder(BLOSSOM),
        made_at: EpochMilliseconds(0),
    }
}

fn inspected(path: &str, inspection: FolderInspection) -> Event {
    Event::WorktreeReported(WorktreeReport::Inspected {
        folder: folder(path),
        inspection,
    })
}

fn made_for(path: &str, made: Result<MadeWorktree, WorktreeFailure>) -> Event {
    Event::WorktreeReported(WorktreeReport::Made {
        folder: folder(path),
        made,
    })
}

fn checked(path: &str, check: WorktreeCheck) -> Event {
    Event::WorktreeReported(WorktreeReport::Checked {
        folder: folder(path),
        check,
    })
}

fn remove(path: &str) -> Event {
    intent(Intent::RemoveWorktree(path.to_owned()))
}

fn choose_a_new_worktree() -> Event {
    choose(NewSessionChoice::WorkPlace(WorkPlace::NewWorktree))
}

fn start_named(name: &str, prompt: &str) -> Event {
    act(ActingIntent::Start {
        agent_identifier: agent(),
        folder: BLOSSOM.to_owned(),
        approval: Approval::AskBeforeCommands,
        prompt: prompt.to_owned(),
        worktree_name: name.to_owned(),
    })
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
        worktree_name: String::new(),
    }
}

fn start(path: &str, prompt: &str) -> Event {
    act(ActingIntent::Start {
        agent_identifier: agent(),
        folder: path.to_owned(),
        approval: Approval::AskBeforeCommands,
        prompt: prompt.to_owned(),
        worktree_name: String::new(),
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
