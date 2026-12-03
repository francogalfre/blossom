use std::sync::Arc;
use std::time::Duration;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus, Step};
use blossom_domain::text::one_line;
use blossom_domain::time::EpochMilliseconds;

use crate::acting;
use crate::adapter::{AdapterStatus, changes, packaged};
use crate::answering;
use crate::catalog::CatalogReport;
use crate::changed;
use crate::command::{Command, CommandSearch};
use crate::connection;
use crate::event::Event;
use crate::fresh::{self, NewSessionForm};
use crate::inbox;
use crate::intent::Intent;
use crate::jump::can_jump_to_the_terminal_of;
use crate::limits::{self, LimitWindow};
use crate::mode::{CommandBar, Mode, Panel, SessionDetail};
use crate::package::{PackageReport, package_of};
use crate::plugin::{PluginIntent, PluginReport};
use crate::preferences::{PeekGrouping, PreferenceChange};
use crate::project::{Project, ProjectName};
use crate::signal::Signal;
use crate::state::{
    Cue, Ear, InboxSubject, IntroductionStep, NotchState, PanelForm, PeekSelection, PendingRequest,
    PutAside, Renaming, Toast, ToastIdentifier, ToastKind, ToastSubject,
};
use crate::worktree;

const REMEMBERED_DISMISSED_SESSIONS: usize = 100;
const LONGEST_GIVEN_TITLE: usize = 60;

pub fn reduce(state: NotchState, event: Event) -> NotchState {
    let issued_toast_count = state.issued_toast_count;
    let shown_toast = match Mode::from(&state) {
        Mode::Toast(toast) => Some(toast.identifier),
        _ => None,
    };
    let raised_request = match &event {
        Event::RequestRaised(request) => Some(request.clone()),
        _ => None,
    };
    let is_approval = approves(&state, &event);
    let shown_request = state.shown_request.clone();
    let is_chosen_by_the_user = matches!(
        event,
        Event::IntentReceived(
            Intent::ResolveRequest { .. }
                | Intent::ResolveRequestWithNote { .. }
                | Intent::AnswerQuestions { .. }
                | Intent::ShowNextRequest(_)
                | Intent::OpenSession(_)
        )
    );
    let is_from_the_user = matches!(event, Event::IntentReceived(_));
    let is_opening_peek = matches!(
        event,
        Event::IntentReceived(Intent::RestPointer | Intent::OpenPeek)
    );
    let was_peeking = state.panel == Some(PanelForm::Peek);
    let was_answering = state.panel == Some(PanelForm::Request);

    let mut state = settle(advance(state, event));
    if state.is_pointer_over_the_toast && !matches!(Mode::from(&state), Mode::Toast(_)) {
        state.is_pointer_over_the_toast = false;
    }

    let has_replaced_the_request = shown_request.is_some() && state.shown_request != shown_request;
    if has_replaced_the_request && state.panel == Some(PanelForm::Request) {
        if is_chosen_by_the_user {
            state.has_panel_opened_by_itself = false;
        } else if !is_from_the_user {
            state.has_panel_opened_by_itself = true;
        }
    }
    if was_answering && !is_from_the_user && state.panel == Some(PanelForm::Inbox) {
        state.has_panel_opened_by_itself = true;
        if !inbox::stays_open(&state) {
            state.panel = None;
            state.inbox_selection = None;
        }
    }
    if is_from_the_user && !was_peeking && state.panel == Some(PanelForm::Peek) {
        state.plugins.ask_for_stale_indicators();
    }

    if state.panel.is_some() {
        state
            .toasts
            .retain(|toast| Some(toast.identifier) != shown_toast || !toast.kind.is_passing());
    }
    let new_toast = state
        .toasts
        .last()
        .filter(|toast| toast.identifier.0 > issued_toast_count)
        .map(|toast| toast.kind)
        .filter(|kind| kind.raises_a_cue());
    let new_request = raised_request
        .filter(|request| is_news(&state, request))
        .map(|_| ToastKind::NeedsYou);
    if let Some(kind) = new_toast.or(new_request)
        && is_heard_over_the_held_cue(&state, kind)
    {
        let number = state.cue.map_or(0, |cue| cue.number) + 1;
        state.cue = Some(Cue { number, kind });
        state.is_cue_held = true;
    }
    let has_the_pointer_opened_peek =
        is_opening_peek && !was_peeking && state.panel == Some(PanelForm::Peek);
    if is_approval || has_the_pointer_opened_peek {
        state.tap_count += 1;
    }
    state
}

fn approves(state: &NotchState, event: &Event) -> bool {
    let (request_identifier, option_identifier, note) = match event {
        Event::IntentReceived(Intent::ResolveRequest {
            request_identifier,
            option_identifier,
        }) => (request_identifier, option_identifier, None),
        Event::IntentReceived(Intent::ResolveRequestWithNote {
            request_identifier,
            option_identifier,
            note,
        }) => (request_identifier, option_identifier, Some(note)),
        _ => return false,
    };
    state
        .requests
        .iter()
        .filter(|request| &request.identifier == request_identifier)
        .filter(|request| match note {
            Some(note) => request.can_be_answered_with_a_note(option_identifier, note),
            None => request.can_be_answered_with(option_identifier),
        })
        .filter_map(|request| request.permission_option(option_identifier))
        .any(|option| option.kind.is_approval())
}

fn is_heard_over_the_held_cue(state: &NotchState, kind: ToastKind) -> bool {
    let Some(held) = state.cue.filter(|_| state.is_cue_held) else {
        return true;
    };
    let is_more_urgent = held
        .sound(&state.preferences)
        .is_none_or(|held| kind.priority() > held.priority());
    state.preferences.plays_sound_of(kind) && is_more_urgent
}

fn is_news(state: &NotchState, request: &Request) -> bool {
    let can_be_shown = PendingRequest::project(state, request).is_some();
    state.is_pending(&request.identifier) && can_be_shown
}

fn advance(mut state: NotchState, event: Event) -> NotchState {
    if let Some(moment) = moment_of(&event) {
        state.latest_moment = state.latest_moment.max(moment);
    }
    match event {
        Event::AgentAnnounced(agent) => {
            limits::changes::withdraw(&mut state, &agent.identifier);
            let known = state
                .agents
                .iter_mut()
                .find(|known| known.identifier == agent.identifier);
            match known {
                Some(known) => *known = agent,
                None => state.agents.push(agent),
            }
        }
        Event::SessionStarted(session) => {
            state
                .sessions
                .retain(|known| known.identifier != session.identifier);
            state
                .dismissed_sessions
                .retain(|dismissed| dismissed.identifier != session.identifier);
            let (session_identifier, since) = (session.identifier.clone(), session.since);
            state.sessions.push(Arc::new(session));
            limits::changes::see(&mut state, &session_identifier, since, false);
        }
        Event::SessionUpdated {
            session_identifier,
            status,
            reason,
            at,
        } => {
            if !status.is_finished() {
                bring_back(&mut state, &session_identifier);
            }
            let session = state.known_session_mut(&session_identifier);
            let change = session.map(|session| {
                let has_changed = session.status != status;
                let worked = (!session.status.is_finished())
                    .then(|| Duration::from_millis(at.0.saturating_sub(session.turn_began.0)));
                if status == SessionStatus::Working && session.status.is_finished() {
                    session.steps.clear();
                    session.output = Output::default();
                    session.turn_began = at;
                }
                if !status.is_finished() {
                    session.changes = None;
                }
                session.status = status;
                session.reason = reason;
                if has_changed {
                    session.since = at;
                    session.activity = None;
                }
                (has_changed, worked)
            });
            let has_ended_a_turn =
                status.is_finished() && change.is_some_and(|(has_changed, _)| has_changed);
            limits::changes::see(&mut state, &session_identifier, at, has_ended_a_turn);
            if let Some((true, worked)) = change
                && let Some(kind) = ToastKind::of_status(status)
                && !is_shorter_than_the_threshold(&state, kind, worked)
            {
                queue_toast(&mut state, session_identifier, kind, worked);
            }
        }
        Event::SessionActed {
            session_identifier,
            activity,
        } => {
            let session = state
                .sessions
                .iter_mut()
                .find(|session| session.identifier == session_identifier)
                .map(Arc::make_mut);
            if let Some(session) = session {
                session.activity = activity;
            }
        }
        Event::SessionTitled {
            session_identifier,
            title,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.title = Some(title);
            }
        }
        Event::SessionBranched {
            session_identifier,
            branch,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.branch = Some(branch);
            }
        }
        Event::SessionProjectNamed {
            session_identifier,
            project,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.project = Some(project);
            }
        }
        Event::SessionPlaced {
            session_identifier,
            terminal,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.terminal = Some(Box::new(terminal));
            }
        }
        Event::StagesUpdated {
            session_identifier,
            stages,
        } => {
            if let Some(session) = state
                .sessions
                .iter_mut()
                .find(|session| session.identifier == session_identifier)
                .map(Arc::make_mut)
            {
                session.stages = stages;
            }
        }
        Event::SubagentsCounted {
            session_identifier,
            running,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.running_subagents = running;
            }
        }
        Event::SessionContextChanged {
            session_identifier,
            context,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.context = context;
            }
        }
        Event::SessionPlanned {
            session_identifier,
            entries,
            at,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.steps = Step::planned(&session.steps, entries, at);
            }
        }
        Event::SessionPrinted {
            session_identifier,
            text,
            is_cut,
        } => {
            if let Some(session) = state.known_session_mut(&session_identifier) {
                session.output.print(&text, is_cut);
            }
        }
        Event::SessionClosed(session_identifier) => {
            state
                .dismissed_sessions
                .retain(|session| session.identifier != session_identifier);
            state
                .sessions
                .retain(|session| session.identifier != session_identifier);
            state
                .requests
                .retain(|request| request.session_identifier != session_identifier);
        }
        Event::LimitsOffered {
            agent_identifier,
            source,
        } => limits::changes::offer(&mut state, agent_identifier, source),
        Event::LimitsRead {
            agent_identifier,
            reading,
            at,
        } => {
            if let Some(window) =
                limits::changes::record(&mut state, &agent_identifier, reading, at)
            {
                queue_limit_toast(&mut state, agent_identifier, window);
            }
        }
        Event::ChangesOffered { agent_identifier } => changed::offer(&mut state, agent_identifier),
        Event::ChangesRead {
            session_identifier,
            changes,
        } => changed::record(&mut state, &session_identifier, changes),
        Event::RequestRaised(request) => {
            let request = answering::as_the_preferences_allow(&state.preferences, request);
            bring_back(&mut state, &request.session_identifier);
            if state.session(&request.session_identifier).is_some() {
                let can_be_shown = PendingRequest::project(&state, &request).is_some();
                let opens_a_panel = can_be_shown && state.panel.is_none();
                if opens_a_panel {
                    state.shown_request = Some(request.identifier.clone());
                    state.panel = Some(PanelForm::Request);
                    state.has_panel_opened_by_itself = true;
                } else if can_be_shown
                    && !matches!(state.panel, Some(PanelForm::Request | PanelForm::Inbox))
                {
                    state.waiting_requests.push(request.identifier.clone());
                }
                state.requests.push(request);
                if opens_a_panel && inbox::holds_several(&state) {
                    open_inbox(&mut state, true);
                }
            }
        }
        Event::RequestWithdrawn(request_identifier) => {
            state
                .requests
                .retain(|request| request.identifier != request_identifier);
        }
        Event::AdapterConnected {
            adapter_identifier,
            display_name,
            agent_identifiers,
        } => {
            acting::changes::forget_capabilities(&mut state, &adapter_identifier);
            changed::withdraw(&mut state, &adapter_identifier);
            changes::connect(
                &mut state,
                &adapter_identifier,
                display_name,
                agent_identifiers,
            );
            if let Some(identifier) = package_of(&state, &adapter_identifier) {
                state.packages.presented(&identifier);
            }
        }
        Event::SessionClaimed {
            adapter_identifier,
            session_identifier,
        } => changes::claim(&mut state, &adapter_identifier, session_identifier),
        Event::AdapterStopped {
            adapter_identifier,
            reason,
        } => {
            let was_starting = state.adapters.iter().any(|adapter| {
                adapter.identifier == adapter_identifier
                    && adapter.status == AdapterStatus::Starting
            });
            limits::changes::stop_reading(&mut state, &adapter_identifier);
            changes::stop(&mut state, &adapter_identifier, reason);
            if let Some(identifier) = package_of(&state, &adapter_identifier)
                && was_starting
            {
                state.packages.failed(&identifier, reason);
            }
        }
        Event::CapabilitiesDeclared {
            agent_identifier,
            capabilities,
        } => acting::changes::declare(&mut state, agent_identifier, capabilities),
        Event::ActionAnswered {
            action_identifier,
            answer,
        } => {
            acting::changes::answer(&mut state, action_identifier, answer.clone());
            if fresh::changes::has_started(&mut state, action_identifier, &answer) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::Act(intent)) => acting::changes::act(&mut state, intent),
        Event::ConfigurationSaveEnded {
            has_unsaved_preferences,
            has_unsaved_adapters,
            has_unsaved_plugins,
        } => {
            state.has_unsaved_preferences = has_unsaved_preferences;
            state.has_unsaved_adapters = has_unsaved_adapters;
            state.has_unsaved_plugins = has_unsaved_plugins;
        }
        Event::IntentReceived(Intent::SwitchAdapter {
            adapter_identifier,
            is_on,
        }) => changes::switch(&mut state, &adapter_identifier, is_on),
        Event::IntentReceived(Intent::AddAdapter { command_line }) => {
            changes::add(&mut state, &command_line);
        }
        Event::IntentReceived(Intent::RemoveAdapter(adapter_identifier)) => {
            let is_not_included = state.adapters.iter().any(|adapter| {
                adapter.identifier == adapter_identifier && adapter.origin().included().is_none()
            });
            if is_not_included {
                changes::remove(&mut state, &adapter_identifier);
            }
        }
        Event::IntentReceived(Intent::RestartAdapter(adapter_identifier)) => {
            changes::restart(&mut state, &adapter_identifier);
        }
        Event::PluginReported(report) => {
            if matches!(
                report,
                PluginReport::Admitted { .. } | PluginReport::Unadmitted(_)
            ) {
                state.catalog.adding = None;
            }
            if let Some((plugin, alert)) = state.plugins.record(report) {
                queue(
                    &mut state,
                    ToastSubject::Alert { plugin, alert },
                    ToastKind::Alert,
                    None,
                );
            }
            follow_the_plugin_panel(&mut state, false);
        }
        Event::CatalogReported(report) => {
            if let CatalogReport::Fetched {
                adapter,
                outcome: Ok(_),
            } = &report
                && state.catalog.is_installing(adapter)
            {
                state.packages.install(&adapter.digest);
            }
            state.catalog.record(&report, &mut state.plugins);
            packaged::withdraw_the_revoked(&mut state);
            follow_the_plugin_panel(&mut state, false);
        }
        Event::PackageReported(report) => {
            if matches!(report, PackageReport::Installed { .. }) {
                state.catalog.installing = None;
            }
            state.packages.record(&report);
            match &report {
                PackageReport::Installed {
                    identifier,
                    outcome: Ok(listing),
                } => {
                    if listing
                        .trial(identifier)
                        .is_some_and(|trial| trial.previous.is_none())
                    {
                        packaged::add(&mut state, identifier);
                    }
                    packaged::rerun(&mut state, identifier);
                }
                PackageReport::Restored { identifier, .. } => {
                    if state.packages.package(identifier).is_some() {
                        packaged::rerun(&mut state, identifier);
                    }
                }
                PackageReport::Listed(_) | PackageReport::Installed { .. } => {}
            }
            packaged::withdraw_the_revoked(&mut state);
        }
        Event::IntentReceived(Intent::ManageCatalog(intent)) => {
            state
                .catalog
                .manage(&intent, &mut state.plugins, &mut state.packages);
        }
        Event::ConnectionReported(report) => connection::changes::record(&mut state, report),
        Event::IntentReceived(Intent::ManageConnection(intent)) => {
            connection::changes::manage(&mut state, &intent);
        }
        Event::IntentReceived(Intent::ManagePlugin(intent)) => {
            let is_opening = matches!(intent, PluginIntent::OpenPanel(_));
            if !is_opening || can_open_a_plugin_panel(&state, true) {
                state.plugins.manage(intent);
                follow_the_plugin_panel(&mut state, is_opening);
            }
        }
        Event::IntentReceived(Intent::DismissFinishedSessions) => {
            dismiss_finished_sessions(&mut state);
        }
        Event::IntentReceived(Intent::ResolveRequest {
            request_identifier,
            option_identifier,
        }) => {
            state.requests.retain(|request| {
                request.identifier != request_identifier
                    || !request.can_be_answered_with(&option_identifier)
            });
        }
        Event::IntentReceived(Intent::ResolveRequestWithNote {
            request_identifier,
            option_identifier,
            note,
        }) => {
            state.requests.retain(|request| {
                request.identifier != request_identifier
                    || !request.can_be_answered_with_a_note(&option_identifier, &note)
            });
        }
        Event::IntentReceived(Intent::AnswerQuestions {
            request_identifier,
            answers,
        }) => {
            state.requests.retain(|request| {
                request.identifier != request_identifier || !request.can_be_answered_by(&answers)
            });
        }
        Event::IntentReceived(Intent::JumpToTerminal(session_identifier)) => {
            let can_jump = state
                .session(&session_identifier)
                .is_some_and(can_jump_to_the_terminal_of);
            if can_jump
                && matches!(
                    state.panel,
                    Some(PanelForm::Peek | PanelForm::Detail(_) | PanelForm::Reply(_))
                )
            {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::ChangePreference(change)) => {
            state.preferences.apply(change);
            state.requests = std::mem::take(&mut state.requests)
                .into_iter()
                .map(|request| answering::as_the_preferences_allow(&state.preferences, request))
                .collect();
            changed::forget_unless_the_preferences_allow(&mut state);
        }
        Event::IntentReceived(Intent::EngagePointer) => {
            if let Some(renaming) = &mut state.renaming {
                renaming.has_pointer_left = false;
            }
            if state.panel.is_none() && state.shown_request.is_some() && !is_introducing(&state) {
                if inbox::holds_several(&state) {
                    open_inbox(&mut state, false);
                } else {
                    state.panel = Some(PanelForm::Request);
                }
            }
        }
        Event::IntentReceived(Intent::RestPointer) => {
            if can_peek(&state) {
                state.panel = Some(PanelForm::Peek);
                state.has_panel_opened_by_itself = true;
            }
        }
        Event::IntentReceived(Intent::OpenPeek) => {
            if can_peek(&state) {
                state.panel = Some(PanelForm::Peek);
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::ClosePeek) => {
            if state.panel == Some(PanelForm::Peek) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::MovePointerAway) => {
            if let Some(renaming) = &mut state.renaming {
                renaming.has_pointer_left = true;
            } else if state.panel == Some(PanelForm::Inbox) && !inbox::asks(&state) {
                state.panel = None;
            } else if matches!(
                state.panel,
                Some(
                    PanelForm::Peek | PanelForm::Detail(_) | PanelForm::Menu | PanelForm::Plugin(_)
                )
            ) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::ShowNextRequest(seen_request)) => {
            if let Some(Panel::Request(shown)) = Panel::open(&state)
                && shown.request.identifier == seen_request
                && let Some(next) = shown.next
            {
                state.shown_request = Some(next.identifier);
            }
        }
        Event::IntentReceived(Intent::PutOffRequest) => {
            if state.panel == Some(PanelForm::Request) {
                leave_the_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::OpenInbox) => {
            if state.panel == Some(PanelForm::Request) && !inbox::items(&state).is_empty() {
                open_inbox(&mut state, false);
            }
        }
        Event::IntentReceived(Intent::SelectInboxRow(subject)) => {
            if state.panel == Some(PanelForm::Inbox) && inbox::lists(&state, &subject) {
                state.inbox_selection = Some(subject);
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::PutAside(subject)) => {
            let is_selected = state.inbox_selection.as_ref() == Some(&subject);
            if state.panel == Some(PanelForm::Inbox) && is_selected {
                put_aside(&mut state, &subject);
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::OpenSession(session_identifier)) => {
            if state.panel == Some(PanelForm::Peek) {
                open_session(&mut state, session_identifier);
            }
        }
        Event::IntentReceived(Intent::ContinueIntroduction) => {
            if is_introducing(&state) {
                if state.introduction == Some(IntroductionStep::Agents) {
                    connection::changes::connect_marked(&mut state);
                }
                state.introduction = state.introduction.and_then(IntroductionStep::next);
            }
        }
        Event::IntentReceived(Intent::CloseIntroduction) => {
            if is_introducing(&state) {
                state.introduction = None;
            }
        }
        Event::IntentReceived(Intent::OpenMenu) => {
            let is_answering = matches!(state.panel, Some(PanelForm::Request | PanelForm::Inbox));
            let is_on_the_ear = matches!(Mode::from(&state), Mode::Idle | Mode::Live(_))
                || state.panel == Some(PanelForm::Peek);
            if (is_on_the_ear || is_answering) && !Ear::from(&state).tiles.is_empty() {
                if is_answering {
                    state.waiting_requests = requests_from_the_shown_one(&state);
                    state.covered_by_the_menu = state.panel.take();
                }
                state.panel = Some(PanelForm::Menu);
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::CloseMenu) => {
            if state.panel == Some(PanelForm::Menu) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::ShowSessions) => {
            if let Some(PanelForm::Detail(session_identifier)) = state.panel.clone() {
                show_sessions(&mut state, session_identifier);
            }
        }
        Event::IntentReceived(Intent::DismissSession(session_identifier)) => {
            let is_open = state.panel == Some(PanelForm::Detail(session_identifier.clone()));
            let can_be_dismissed = SessionDetail::project(&state, &session_identifier)
                .is_some_and(|detail| detail.can_be_dismissed);
            let position = state
                .sessions
                .iter()
                .position(|session| session.identifier == session_identifier);
            if is_open
                && can_be_dismissed
                && let Some(position) = position
            {
                let dismissed = state.sessions.remove(position);
                remember_dismissed(&mut state, [dismissed]);
            }
        }
        Event::IntentReceived(Intent::ChooseSelectedRow) => {
            if state.panel == Some(PanelForm::Inbox) {
                open_the_selected_inbox_row(&mut state);
            } else if is_browsing_peek(&state) {
                match state.peek_selection.clone() {
                    Some(PeekSelection::Session(session_identifier)) => {
                        open_session(&mut state, session_identifier);
                    }
                    Some(PeekSelection::Project(project)) => toggle_project(&mut state, project),
                    Some(PeekSelection::Folded(name)) => toggle_folded_project(&mut state, name),
                    None => {}
                }
            }
        }
        Event::IntentReceived(Intent::SelectNextRow) => select_row(&mut state, 1),
        Event::IntentReceived(Intent::SelectPreviousRow) => select_row(&mut state, -1),
        Event::IntentReceived(Intent::ToggleProject(project)) => {
            if is_browsing_peek(&state) {
                toggle_project(&mut state, project);
            }
        }
        Event::IntentReceived(Intent::ToggleFoldedProject(name)) => {
            if is_browsing_peek(&state) {
                toggle_folded_project(&mut state, name);
            }
        }
        Event::IntentReceived(Intent::BeginRenaming) => {
            if let Some(PeekSelection::Session(session_identifier)) = state.peek_selection.clone()
                && is_browsing_peek(&state)
            {
                state.renaming = Some(Renaming {
                    session_identifier,
                    has_pointer_left: false,
                });
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::RenameSession {
            session_identifier,
            title,
        }) => {
            let is_renamed = state
                .renaming
                .as_ref()
                .is_some_and(|renaming| renaming.session_identifier == session_identifier);
            if is_renamed && let Some(session) = state.known_session_mut(&session_identifier) {
                session.given_title = one_line(&title, LONGEST_GIVEN_TITLE);
                end_renaming(&mut state);
            }
        }
        Event::IntentReceived(Intent::ToggleCommandBar) => {
            if is_introducing(&state) && state.introduction == Some(IntroductionStep::Keyboard) {
                state.introduction = None;
            }
            if matches!(state.panel, Some(PanelForm::Command(_))) {
                close_to_the_waiting_request(&mut state);
            } else {
                state.panel = Some(PanelForm::Command(CommandSearch::default()));
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::CloseCommandBar) => {
            if matches!(state.panel, Some(PanelForm::Command(_))) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::StepBack) => step_back(&mut state),
        Event::IntentReceived(Intent::OpenReply(session_identifier)) => {
            open_reply(&mut state, session_identifier);
        }
        Event::IntentReceived(Intent::CloseReply) => {
            if matches!(state.panel, Some(PanelForm::Reply(_))) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::OpenNewSession) => {
            if state.panel == Some(PanelForm::Peek) && fresh::changes::is_offered(&state) {
                let folder = fresh::changes::folder_of_the_selection(&state);
                state.panel = Some(PanelForm::NewSession(Box::new(NewSessionForm::new(folder))));
                state.has_panel_opened_by_itself = false;
            }
        }
        Event::IntentReceived(Intent::CloseNewSession) => {
            if matches!(state.panel, Some(PanelForm::NewSession(_))) {
                close_to_the_waiting_request(&mut state);
            }
        }
        Event::IntentReceived(Intent::ChooseForNewSession(choice)) => {
            fresh::changes::choose(&mut state, choice);
        }
        Event::IntentReceived(Intent::RemoveWorktree(path)) => {
            worktree::changes::remove(&mut state, &path);
        }
        Event::WorktreeReported(report) => worktree::changes::report(&mut state, report),
        Event::IntentReceived(Intent::SearchCommands(query)) => {
            if let Some(PanelForm::Command(search)) = &mut state.panel {
                search.query = query;
                search.selected = None;
            }
        }
        Event::IntentReceived(Intent::SelectNextCommand) => select_command(&mut state, 1),
        Event::IntentReceived(Intent::SelectPreviousCommand) => select_command(&mut state, -1),
        Event::IntentReceived(Intent::RunCommand(command)) => run_command(&mut state, command),
        Event::SignalReceived(Signal::ToastElapsed(toast_identifier)) => {
            let is_first = state
                .toasts
                .first()
                .is_some_and(|toast| toast.identifier == toast_identifier);
            if is_first && !state.is_pointer_over_the_toast {
                let elapsed = state.toasts.remove(0);
                if let Some(next) = state.toasts.first_mut()
                    && next.kind == elapsed.kind
                {
                    next.arrival = elapsed.arrival;
                }
            }
        }
        Event::SignalReceived(Signal::CueElapsed(number)) => {
            if state.cue.is_some_and(|cue| cue.number == number) {
                state.is_cue_held = false;
            }
        }
        Event::SignalReceived(Signal::FullScreenChanged { is_in_front }) => {
            state.is_full_screen_application_in_front = is_in_front;
        }
        Event::SignalReceived(Signal::ScreenFillingChanged { is_in_front }) => {
            state.is_screen_filling_application_in_front = is_in_front;
        }
        Event::SignalReceived(Signal::PointerOverToastChanged { is_over }) => {
            state.is_pointer_over_the_toast = is_over;
        }
        Event::SignalReceived(Signal::IndicatorsAged { round }) => {
            state.plugins.age_indicators(round);
        }
        Event::SignalReceived(Signal::UpdateConditionsReported(conditions)) => {
            state.update_conditions = Some(conditions);
        }
        Event::SignalReceived(Signal::AlarmRang { at }) => limits::ask_what_is_due(&mut state, at),
        Event::SignalReceived(Signal::AutomationRefused(bundle_identifier)) => {
            if !state.told_automation_refusals.contains(&bundle_identifier) {
                state.told_automation_refusals.push(bundle_identifier);
                queue(
                    &mut state,
                    ToastSubject::Automation,
                    ToastKind::Automation,
                    None,
                );
            }
        }
    }
    state
}

fn is_introducing(state: &NotchState) -> bool {
    matches!(Panel::open(state), Some(Panel::Introduction(_)))
}

fn bring_back(state: &mut NotchState, session_identifier: &SessionIdentifier) {
    let position = state
        .dismissed_sessions
        .iter()
        .position(|session| &session.identifier == session_identifier);
    if let Some(position) = position {
        let session = state.dismissed_sessions.remove(position);
        state.sessions.push(session);
    }
}

fn requests_from_the_shown_one(state: &NotchState) -> Vec<RequestIdentifier> {
    let others = PendingRequest::all(state)
        .into_iter()
        .map(|request| request.identifier)
        .filter(|identifier| Some(identifier) != state.shown_request.as_ref());
    state.shown_request.iter().cloned().chain(others).collect()
}

fn close_to_the_waiting_request(state: &mut NotchState) {
    let covered = state
        .covered_by_the_menu
        .take()
        .filter(|_| state.panel == Some(PanelForm::Menu));
    let waiting = std::mem::take(&mut state.waiting_requests);
    state.panel = waiting.into_iter().next().map(|request_identifier| {
        state.shown_request = Some(request_identifier);
        PanelForm::Request
    });
    state.has_panel_opened_by_itself = true;
    let opens_the_inbox = match covered {
        Some(PanelForm::Inbox) => true,
        Some(_) => false,
        None => state.panel.is_some() && inbox::holds_several(state),
    };
    if opens_the_inbox {
        open_inbox(state, true);
    }
}

fn open_inbox(state: &mut NotchState, has_opened_by_itself: bool) {
    state.panel = Some(PanelForm::Inbox);
    state.has_panel_opened_by_itself = has_opened_by_itself;
    state.returns_to_the_inbox = false;
    state.inbox_selection = inbox::items(state)
        .into_iter()
        .next()
        .map(|item| item.subject);
}

fn leave_the_request(state: &mut NotchState) {
    if state.returns_to_the_inbox && !inbox::items(state).is_empty() {
        open_inbox(state, false);
    } else {
        state.panel = None;
    }
}

fn open_the_selected_inbox_row(state: &mut NotchState) {
    match state.inbox_selection.clone() {
        Some(InboxSubject::Request(request_identifier)) => {
            state.shown_request = Some(request_identifier);
            state.panel = Some(PanelForm::Request);
            state.has_panel_opened_by_itself = false;
            state.returns_to_the_inbox = true;
        }
        Some(InboxSubject::Session(session_identifier)) => {
            open_session(state, session_identifier);
        }
        None => {}
    }
}

fn put_aside(state: &mut NotchState, subject: &InboxSubject) {
    let session_identifier = match subject {
        InboxSubject::Session(session_identifier) => Some(session_identifier.clone()),
        InboxSubject::Request(request_identifier) => state
            .requests
            .iter()
            .find(|request| &request.identifier == request_identifier)
            .map(|request| request.session_identifier.clone()),
    };
    if let Some(session_identifier) = session_identifier {
        remember_put_aside(state, &session_identifier);
    }
}

fn remember_put_aside(state: &mut NotchState, session_identifier: &SessionIdentifier) {
    let Some(aside) = state
        .session(session_identifier)
        .map(|session| PutAside::of(state, session))
    else {
        return;
    };
    state
        .put_aside
        .retain(|kept| &kept.session_identifier != session_identifier);
    state.put_aside.push(aside);
}

fn moment_of(event: &Event) -> Option<EpochMilliseconds> {
    match event {
        Event::SessionStarted(session) => Some(session.since),
        Event::SessionUpdated { at, .. }
        | Event::SessionPlanned { at, .. }
        | Event::LimitsRead { at, .. }
        | Event::SignalReceived(Signal::AlarmRang { at }) => Some(*at),
        Event::RequestRaised(request) => Some(request.asked_at),
        _ => None,
    }
}

fn show_sessions(state: &mut NotchState, session_identifier: SessionIdentifier) {
    let project = state.session(&session_identifier).and_then(Project::of);
    if let Some(project) = project
        && !state.open_projects.contains(&project)
    {
        state.open_projects.push(project);
    }
    let name = state.session(&session_identifier).map(ProjectName::of);
    if let Some(name) = name
        && name.is_folded(state)
        && !state.unfolded_projects.contains(&name)
    {
        state.unfolded_projects.push(name);
    }
    state.peek_selection = Some(PeekSelection::Session(session_identifier));
    state.panel = Some(PanelForm::Peek);
    state.has_panel_opened_by_itself = false;
}

fn can_peek(state: &NotchState) -> bool {
    let is_on_the_ear = matches!(Mode::from(state), Mode::Idle | Mode::Live(_))
        && !Ear::from(state).tiles.is_empty();
    is_on_the_ear && state.shown_request.is_none()
}

fn step_back(state: &mut NotchState) {
    if state.renaming.is_some() {
        end_renaming(state);
        return;
    }
    match state.panel.clone() {
        Some(PanelForm::Detail(session_identifier)) => show_sessions(state, session_identifier),
        Some(PanelForm::Reply(session_identifier)) => {
            state.panel = Some(PanelForm::Detail(session_identifier));
        }
        Some(PanelForm::Request) => leave_the_request(state),
        Some(PanelForm::Inbox) => state.panel = None,
        Some(PanelForm::Plugin(_)) => {
            state.plugins.manage(PluginIntent::ClosePanel);
            follow_the_plugin_panel(state, false);
        }
        Some(
            PanelForm::Peek | PanelForm::Menu | PanelForm::Command(_) | PanelForm::NewSession(_),
        ) => {
            close_to_the_waiting_request(state);
        }
        None if is_introducing(state) => state.introduction = None,
        None => {}
    }
}

fn can_open_a_plugin_panel(state: &NotchState, is_asked_by_the_user: bool) -> bool {
    match state.panel {
        None => !is_introducing(state),
        Some(PanelForm::Plugin(_) | PanelForm::Peek) => is_asked_by_the_user,
        Some(_) => false,
    }
}

fn follow_the_plugin_panel(state: &mut NotchState, is_asked_by_the_user: bool) {
    let open = state.plugins.panel.as_ref().map(|open| open.plugin.clone());
    let shown = match &state.panel {
        Some(PanelForm::Plugin(identifier)) => Some(identifier.clone()),
        _ => None,
    };
    match open {
        Some(plugin) if shown.as_ref() == Some(&plugin) => {
            state.has_panel_opened_by_itself &= !is_asked_by_the_user;
        }
        Some(plugin) if can_open_a_plugin_panel(state, is_asked_by_the_user) => {
            state.panel = Some(PanelForm::Plugin(plugin));
            state.has_panel_opened_by_itself = !is_asked_by_the_user;
        }
        Some(_) => state.plugins.manage(PluginIntent::ClosePanel),
        None if shown.is_some() => close_to_the_waiting_request(state),
        None => {}
    }
}

fn dismiss_finished_sessions(state: &mut NotchState) {
    let (dismissed, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut state.sessions)
        .into_iter()
        .partition(|session| state.can_be_dismissed(session));
    state.sessions = kept;
    remember_dismissed(state, dismissed);
}

fn remember_dismissed(state: &mut NotchState, dismissed: impl IntoIterator<Item = Arc<Session>>) {
    state.dismissed_sessions.extend(dismissed);
    let forgotten_count = state
        .dismissed_sessions
        .len()
        .saturating_sub(REMEMBERED_DISMISSED_SESSIONS);
    state.dismissed_sessions.drain(..forgotten_count);
}

fn open_session(state: &mut NotchState, session_identifier: SessionIdentifier) {
    if state.session(&session_identifier).is_none() {
        return;
    }
    let request = PendingRequest::all(state)
        .into_iter()
        .find(|request| request.session_identifier == session_identifier);
    match request {
        Some(request) => {
            state.shown_request = Some(request.identifier);
            state.panel = Some(PanelForm::Request);
        }
        None => {
            remember_put_aside(state, &session_identifier);
            state.panel = Some(PanelForm::Detail(session_identifier));
        }
    }
    state.has_panel_opened_by_itself = false;
}

fn open_reply(state: &mut NotchState, session_identifier: SessionIdentifier) {
    let is_offered = match Mode::from(&*state) {
        Mode::Toast(toast) => toast.reply.as_ref() == Some(&session_identifier),
        Mode::Panel(Panel::Detail(detail)) => {
            detail.row.identifier == session_identifier && detail.can_reply
        }
        _ => false,
    };
    if !is_offered {
        return;
    }
    let subject = ToastSubject::Session(session_identifier.clone());
    state.toasts.retain(|toast| toast.subject != subject);
    remember_put_aside(state, &session_identifier);
    state.acting.failure = None;
    state.panel = Some(PanelForm::Reply(session_identifier));
    state.has_panel_opened_by_itself = false;
}

fn is_browsing_peek(state: &NotchState) -> bool {
    state.panel == Some(PanelForm::Peek) && state.renaming.is_none()
}

fn end_renaming(state: &mut NotchState) {
    if state
        .renaming
        .take()
        .is_some_and(|renaming| renaming.has_pointer_left)
    {
        close_to_the_waiting_request(state);
    }
}

fn select_row(state: &mut NotchState, step: isize) {
    if state.panel == Some(PanelForm::Inbox) {
        select_inbox_row(state, step);
        return;
    }
    if !is_browsing_peek(state) {
        return;
    }
    let Some(Panel::Peek(peek)) = Panel::open(state) else {
        return;
    };
    let rows = peek.selections();
    let selected = rows.iter().position(|(_, is_selected)| *is_selected);
    let next = match selected {
        Some(index) => index
            .saturating_add_signed(step)
            .min(rows.len().saturating_sub(1)),
        None if step > 0 => 0,
        None => rows.len().saturating_sub(1),
    };
    state.peek_selection = rows.into_iter().nth(next).map(|(selection, _)| selection);
}

fn select_inbox_row(state: &mut NotchState, step: isize) {
    let subjects: Vec<InboxSubject> = inbox::items(state)
        .into_iter()
        .map(|item| item.subject)
        .collect();
    let selected = subjects
        .iter()
        .position(|subject| state.inbox_selection.as_ref() == Some(subject));
    let next = selected.map_or(0, |index| {
        index
            .saturating_add_signed(step)
            .min(subjects.len().saturating_sub(1))
    });
    state.inbox_selection = subjects.into_iter().nth(next);
    state.has_panel_opened_by_itself = false;
}

fn toggle_project(state: &mut NotchState, project: Project) {
    if !project.is_grouped(state) {
        return;
    }
    toggle(&mut state.open_projects, project);
}

fn toggle_folded_project(state: &mut NotchState, name: ProjectName) {
    if !name.is_folded(state) {
        return;
    }
    toggle(&mut state.unfolded_projects, name);
}

fn toggle<Key: PartialEq>(open: &mut Vec<Key>, key: Key) {
    if open.contains(&key) {
        open.retain(|opened| *opened != key);
    } else {
        open.push(key);
    }
}

fn select_command(state: &mut NotchState, step: isize) {
    let Some(PanelForm::Command(search)) = &state.panel else {
        return;
    };
    let commands: Vec<Command> = CommandBar::project(state, search)
        .commands()
        .cloned()
        .collect();
    let next = match commands
        .iter()
        .position(|command| search.selected.as_ref() == Some(command))
    {
        Some(index) => index
            .saturating_add_signed(step)
            .min(commands.len().saturating_sub(1)),
        None => 0,
    };
    if let Some(PanelForm::Command(search)) = &mut state.panel {
        search.selected = commands.get(next).cloned();
    }
}

fn run_command(state: &mut NotchState, command: Command) {
    if !CommandBar::offers(state, &command) {
        return;
    }
    match command {
        Command::OpenInbox => {
            open_inbox(state, false);
            state.has_panel_opened_from_the_command_bar = true;
        }
        Command::ShowRequest(request_identifier) => {
            state.shown_request = Some(request_identifier);
            state.panel = Some(PanelForm::Request);
            state.has_panel_opened_by_itself = false;
            state.has_panel_opened_from_the_command_bar = true;
        }
        Command::OpenSession(session_identifier) => {
            open_session(state, session_identifier);
            state.has_panel_opened_from_the_command_bar = true;
        }
        Command::ToggleProject(project) => {
            if let Some(PanelForm::Command(search)) = &mut state.panel {
                toggle(&mut search.open_projects, project.clone());
                search.selected = Some(Command::ToggleProject(project));
            }
        }
        Command::AskPlugin { plugin, command } => {
            state
                .plugins
                .manage(PluginIntent::RunCommand { plugin, command });
            close_to_the_waiting_request(state);
        }
        Command::OpenPluginPanel(plugin) => {
            state.panel = None;
            state.plugins.manage(PluginIntent::OpenPanel(plugin));
            follow_the_plugin_panel(state, true);
            if state.panel.is_some() {
                state.has_panel_opened_from_the_command_bar = true;
            } else {
                close_to_the_waiting_request(state);
            }
        }
        Command::NewSession => {
            state.panel = Some(PanelForm::NewSession(Box::new(NewSessionForm::new(None))));
            state.has_panel_opened_by_itself = false;
            state.has_panel_opened_from_the_command_bar = true;
        }
        Command::DismissFinishedSessions => {
            dismiss_finished_sessions(state);
            close_to_the_waiting_request(state);
        }
        Command::HideUntilNeeded => {
            let hides_until_needed = !state.preferences.hides_until_needed;
            state
                .preferences
                .apply(PreferenceChange::HidesUntilNeeded(hides_until_needed));
            close_to_the_waiting_request(state);
        }
        Command::OpenSettings | Command::Quit => close_to_the_waiting_request(state),
    }
}

fn is_shorter_than_the_threshold(
    state: &NotchState,
    kind: ToastKind,
    worked: Option<Duration>,
) -> bool {
    let least = state.preferences.done_threshold.least_working_time();
    kind == ToastKind::Done && worked.is_some_and(|worked| worked < least)
}

fn queue_toast(
    state: &mut NotchState,
    session_identifier: SessionIdentifier,
    kind: ToastKind,
    worked: Option<Duration>,
) {
    let has_a_known_agent = state
        .session(&session_identifier)
        .is_some_and(|session| state.agent_of(session).is_some());
    if has_a_known_agent {
        queue(
            state,
            ToastSubject::Session(session_identifier),
            kind,
            worked.filter(|worked| kind == ToastKind::Done && worked.as_secs() > 0),
        );
    }
}

fn queue_limit_toast(
    state: &mut NotchState,
    agent_identifier: AgentIdentifier,
    window: LimitWindow,
) {
    let is_known = state
        .agents
        .iter()
        .any(|agent| agent.identifier == agent_identifier);
    if is_known {
        queue(
            state,
            ToastSubject::Limit {
                agent_identifier,
                window,
            },
            ToastKind::Limit,
            None,
        );
    }
}

fn queue(state: &mut NotchState, subject: ToastSubject, kind: ToastKind, worked: Option<Duration>) {
    state.issued_toast_count += 1;
    let identifier = ToastIdentifier(state.issued_toast_count);
    state.toasts.push(Toast {
        identifier,
        arrival: identifier,
        subject,
        kind,
        worked,
    });
}

fn settle(mut state: NotchState) -> NotchState {
    changes::forget_sessions_that_left(&mut state);
    acting::changes::follow(&mut state);
    fresh::changes::follow(&mut state);
    worktree::changes::follow(&mut state);

    let pending = PendingRequest::all(&state);
    let is_shown_request_pending = pending
        .iter()
        .any(|request| Some(&request.identifier) == state.shown_request.as_ref());
    let put_aside = std::mem::take(&mut state.put_aside);
    state.put_aside = put_aside
        .into_iter()
        .filter(|aside| {
            state
                .session(&aside.session_identifier)
                .is_some_and(|session| aside.covers(&state, session))
        })
        .collect();
    if state.returns_to_the_inbox
        && state.panel == Some(PanelForm::Request)
        && !is_shown_request_pending
    {
        state.panel = Some(PanelForm::Inbox);
    }
    if !is_shown_request_pending {
        state.shown_request = pending.first().map(|request| request.identifier.clone());
    }

    let is_concealed = state.is_concealed();
    let toasts = std::mem::take(&mut state.toasts);
    state.toasts = toasts
        .into_iter()
        .filter(|toast| !is_concealed && is_still_true(&state, toast))
        .collect();

    let has_an_ear = !Ear::from(&state).tiles.is_empty();
    state.panel = state.panel.take().and_then(|form| match form {
        PanelForm::Command(search) => Some(PanelForm::Command(keep_offered(&state, search))),
        _ if is_concealed && !state.has_panel_opened_from_the_command_bar => None,
        PanelForm::Request => state.shown_request.is_some().then_some(form),
        PanelForm::Inbox => inbox::stays_open(&state).then_some(form),
        PanelForm::Detail(ref session_identifier) | PanelForm::Reply(ref session_identifier)
            if state.session(session_identifier).is_some() =>
        {
            Some(form)
        }
        PanelForm::Menu => has_an_ear.then_some(form),
        PanelForm::NewSession(_) => Some(form),
        PanelForm::Plugin(ref plugin_identifier) => state
            .plugins
            .shows_the_panel_of(plugin_identifier)
            .then_some(form),
        PanelForm::Peek | PanelForm::Detail(_) | PanelForm::Reply(_) => {
            has_an_ear.then_some(PanelForm::Peek)
        }
    });
    let shows_the_open_plugin_panel = matches!(
        &state.panel,
        Some(PanelForm::Plugin(plugin_identifier))
            if state.plugins.shows_the_panel_of(plugin_identifier)
    );
    if state.plugins.panel.is_some() && !shows_the_open_plugin_panel {
        state.plugins.manage(PluginIntent::ClosePanel);
    }
    state.has_panel_opened_by_itself = state.has_panel_opened_by_itself && state.panel.is_some();
    state.has_panel_opened_from_the_command_bar =
        state.has_panel_opened_from_the_command_bar && state.panel.is_some();
    state.returns_to_the_inbox &= state.panel == Some(PanelForm::Request);
    if state.panel != Some(PanelForm::Menu) {
        state.covered_by_the_menu = None;
    }
    let is_in_the_inbox = state.panel == Some(PanelForm::Inbox);
    let listed = inbox::items(&state);
    let selection = state
        .inbox_selection
        .take()
        .filter(|selected| is_in_the_inbox && listed.iter().any(|item| &item.subject == selected));
    state.inbox_selection = selection.or_else(|| {
        listed
            .into_iter()
            .next()
            .filter(|_| is_in_the_inbox)
            .map(|item| item.subject)
    });
    let is_under_another_panel = !matches!(
        state.panel,
        None | Some(PanelForm::Request | PanelForm::Inbox)
    );
    state.waiting_requests.retain(|waiting| {
        is_under_another_panel && pending.iter().any(|request| &request.identifier == waiting)
    });
    let is_peeking = state.panel == Some(PanelForm::Peek);
    let keeps_open_projects = is_peeking
        || matches!(
            state.panel,
            Some(PanelForm::Detail(_) | PanelForm::Reply(_))
        );
    let open_projects = std::mem::take(&mut state.open_projects);
    state.open_projects = open_projects
        .into_iter()
        .filter(|project| keeps_open_projects && project.is_grouped(&state))
        .collect();
    let unfolded_projects = std::mem::take(&mut state.unfolded_projects);
    state.unfolded_projects = unfolded_projects
        .into_iter()
        .filter(|name| keeps_open_projects && name.is_folded(&state))
        .collect();
    state.peek_selection = state
        .peek_selection
        .take()
        .filter(|_| is_peeking)
        .and_then(|selection| listed_selection(&state, selection));
    let is_renaming_the_selection = state.renaming.as_ref().is_some_and(|renaming| {
        state.peek_selection == Some(PeekSelection::Session(renaming.session_identifier.clone()))
    });
    if !is_renaming_the_selection {
        end_renaming(&mut state);
    }
    state
}

fn listed_selection(state: &NotchState, selection: PeekSelection) -> Option<PeekSelection> {
    match (state.preferences.peek_grouping, selection) {
        (PeekGrouping::Agent, PeekSelection::Session(session_identifier)) => {
            let session = state.session(&session_identifier)?;
            match Project::of(session) {
                Some(project)
                    if project.is_grouped(state) && !state.open_projects.contains(&project) =>
                {
                    Some(PeekSelection::Project(project))
                }
                _ => Some(PeekSelection::Session(session_identifier)),
            }
        }
        (PeekGrouping::Agent, PeekSelection::Project(project)) => project
            .is_grouped(state)
            .then_some(PeekSelection::Project(project)),
        (PeekGrouping::Project, PeekSelection::Session(session_identifier)) => {
            let name = ProjectName::of(state.session(&session_identifier)?);
            if name.is_folded(state) && !state.unfolded_projects.contains(&name) {
                Some(PeekSelection::Folded(name))
            } else {
                Some(PeekSelection::Session(session_identifier))
            }
        }
        (PeekGrouping::Project, PeekSelection::Folded(name)) => {
            name.is_folded(state).then_some(PeekSelection::Folded(name))
        }
        (PeekGrouping::Agent, PeekSelection::Folded(_))
        | (PeekGrouping::Project, PeekSelection::Project(_)) => None,
    }
}

fn keep_offered(state: &NotchState, search: CommandSearch) -> CommandSearch {
    let open_projects: Vec<Project> = search
        .open_projects
        .into_iter()
        .filter(|project| project.is_grouped(state))
        .collect();
    let search = CommandSearch {
        open_projects,
        ..search
    };
    let is_offered = CommandBar::project(state, &search)
        .commands()
        .any(|command| search.selected.as_ref() == Some(command));
    CommandSearch {
        selected: search.selected.filter(|_| is_offered),
        ..search
    }
}

fn is_still_true(state: &NotchState, toast: &Toast) -> bool {
    match &toast.subject {
        ToastSubject::Session(session_identifier) => {
            let is_said_by_a_request = toast.kind == ToastKind::NeedsYou
                && state
                    .requests
                    .iter()
                    .any(|request| &request.session_identifier == session_identifier);
            let status = state
                .session(session_identifier)
                .map(|session| session.status);
            !is_said_by_a_request && status.and_then(ToastKind::of_status) == Some(toast.kind)
        }
        ToastSubject::Alert { plugin, .. } => {
            state.plugins.is_enabled(plugin) && state.plugins.is_alerting(plugin)
        }
        ToastSubject::Limit {
            agent_identifier, ..
        } => state
            .agents
            .iter()
            .any(|agent| &agent.identifier == agent_identifier),
        ToastSubject::Automation => true,
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
    use blossom_domain::priority::Priority;
    use blossom_domain::request::{
        Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
        Question, QuestionOption, QuestionRequest, Request, RequestIdentifier, RequestKind,
    };
    use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
    use blossom_domain::time::EpochMilliseconds;

    use super::*;
    use crate::outcome::{Outcome, outcomes};
    use crate::preferences::{
        Accent, DoneThreshold, LimitThreshold, PeekGrouping, PreferenceChange, Preferences, Scheme,
        Screen, Shortcut,
    };
    use crate::state::{Cue, Ear, PendingRequest, RequestSource, ToastKind};

    #[test]
    fn a_started_session_puts_its_agent_in_the_ear() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
            Event::SessionStarted(session("first", "borealis")),
        ]);

        let ear = Ear::from(&state);

        assert_eq!(ear.tiles, [agent("borealis")]);
        assert_eq!(ear.overflow_count, 0);
        assert_eq!(ear.priority, Priority::Routine);
    }

    #[test]
    fn the_most_urgent_thing_decides_the_priority() {
        let finished = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Completed,
                reason: None,
                at: EpochMilliseconds(0),
            },
        ]);
        assert_eq!(Ear::from(&finished).priority, Priority::Done);

        let waiting = reduce(finished, Event::RequestRaised(request("tests", "second")));
        assert_eq!(Ear::from(&waiting).priority, Priority::NeedsYou);
    }

    #[test]
    fn a_request_from_an_unknown_session_is_cancelled() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
        ]);
        let raised = Event::RequestRaised(request("tests", "unknown"));

        let unchanged = reduce(working.clone(), raised.clone());

        assert_eq!(unchanged, working);
        assert_eq!(
            outcomes(&working.requests, &raised, &unchanged),
            [cancelled("tests")]
        );
    }

    #[test]
    fn an_event_copies_only_the_session_it_changes() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
        ]);

        let titled = reduce(
            state.clone(),
            Event::SessionTitled {
                session_identifier: SessionIdentifier("first".to_owned()),
                title: "Refactor the reducer".to_owned(),
            },
        );

        assert!(!Arc::ptr_eq(&state.sessions[0], &titled.sessions[0]));
        assert!(Arc::ptr_eq(&state.sessions[1], &titled.sessions[1]));
        assert_eq!(state.sessions[0].title, None);
        assert_eq!(
            titled.sessions[0].title.as_deref(),
            Some("Refactor the reducer")
        );
    }

    #[test]
    fn dismissing_keeps_the_sessions_still_working() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "borealis")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Failed,
                reason: None,
                at: EpochMilliseconds(0),
            },
            Event::IntentReceived(Intent::DismissFinishedSessions),
        ]);

        assert_eq!(state.sessions, [Arc::new(session("second", "borealis"))]);
        assert_eq!(Ear::from(&state).tiles, [agent("borealis")]);
    }

    #[test]
    fn dismissing_keeps_a_finished_session_that_still_asks() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "second")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Failed,
                reason: None,
                at: EpochMilliseconds(0),
            },
        ]);
        let dismissal = Event::IntentReceived(Intent::DismissFinishedSessions);

        let dismissed = reduce(waiting.clone(), dismissal.clone());

        assert_eq!(dismissed, waiting);
        assert!(outcomes(&waiting.requests, &dismissal, &dismissed).is_empty());

        let answered = reduce(dismissed, Event::IntentReceived(resolve("tests", "allow")));
        let cleared = reduce(answered, dismissal);

        assert_eq!(cleared.sessions, [Arc::new(session("second", "aurora"))]);
        assert_eq!(cleared.requests, [request("deploy", "second")]);
    }

    #[test]
    fn a_waiting_session_needs_you_and_survives_a_dismissal() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Waiting,
                reason: None,
                at: EpochMilliseconds(0),
            },
        ]);
        assert_eq!(Ear::from(&waiting).priority, Priority::NeedsYou);

        let dismissed = reduce(
            waiting.clone(),
            Event::IntentReceived(Intent::DismissFinishedSessions),
        );
        assert_eq!(dismissed, waiting);

        let resumed = reduce(
            dismissed,
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Working,
                reason: None,
                at: EpochMilliseconds(0),
            },
        );
        assert_eq!(Ear::from(&resumed).priority, Priority::Routine);
    }

    #[test]
    fn a_closed_session_leaves_at_once_and_cancels_its_request() {
        let pending = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "second")),
        ]);
        let closing = Event::SessionClosed(SessionIdentifier("first".to_owned()));

        let closed = reduce(pending.clone(), closing.clone());

        assert_eq!(closed.sessions, [Arc::new(session("second", "aurora"))]);
        assert_eq!(closed.requests, [request("deploy", "second")]);
        assert_eq!(
            outcomes(&pending.requests, &closing, &closed),
            [cancelled("tests")]
        );
    }

    #[test]
    fn closing_an_unknown_session_changes_nothing() {
        let pending = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
        ]);
        let closing = Event::SessionClosed(SessionIdentifier("unknown".to_owned()));

        let unchanged = reduce(pending.clone(), closing.clone());

        assert_eq!(unchanged, pending);
        assert!(outcomes(&pending.requests, &closing, &unchanged).is_empty());
    }

    #[test]
    fn a_withdrawn_request_leaves_the_state() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "first")),
        ]);

        let withdrawal = Event::RequestWithdrawn(RequestIdentifier("tests".to_owned()));

        let withdrawn = reduce(waiting.clone(), withdrawal.clone());

        assert_eq!(withdrawn.requests, [request("deploy", "first")]);
        assert_eq!(withdrawn.sessions, [Arc::new(session("first", "aurora"))]);
        assert_eq!(
            outcomes(&waiting.requests, &withdrawal, &withdrawn),
            [cancelled("tests")]
        );
    }

    #[test]
    fn a_request_whose_description_was_cut_is_rejected_and_never_allowed() {
        let cut = Request {
            kind: RequestKind::Permission(PermissionRequest {
                description: Description::read(&"x".repeat(8193)),
                options: vec![
                    allow_option(),
                    PermissionOption {
                        identifier: OptionIdentifier("reject".to_owned()),
                        name: "Reject".to_owned(),
                        kind: PermissionOptionKind::RejectOnce,
                        takes_note: false,
                    },
                ],
                content: None,
            }),
            ..request("long", "first")
        };
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(cut),
        ]);

        let allowed = reduce(
            waiting.clone(),
            Event::IntentReceived(resolve("long", "allow")),
        );
        assert_eq!(allowed.requests, waiting.requests);
        assert_eq!(allowed.tap_count, waiting.tap_count);

        let rejected = reduce(waiting, Event::IntentReceived(resolve("long", "reject")));
        assert!(rejected.requests.is_empty());
    }

    #[test]
    fn resolving_a_request_takes_an_option_the_agent_offered() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "first")),
        ]);

        for ignored in [resolve("tests", "postpone"), resolve("unknown", "allow")] {
            let ignored = Event::IntentReceived(ignored);
            let unchanged = reduce(waiting.clone(), ignored.clone());
            assert_eq!(unchanged, waiting);
            assert!(outcomes(&waiting.requests, &ignored, &unchanged).is_empty());
        }

        let resolution = Event::IntentReceived(resolve("tests", "allow"));
        let resolved = reduce(waiting.clone(), resolution.clone());
        assert_eq!(resolved.requests, [request("deploy", "first")]);
        assert_eq!(Ear::from(&resolved).priority, Priority::NeedsYou);
        assert_eq!(
            outcomes(&waiting.requests, &resolution, &resolved),
            [(
                RequestIdentifier("tests".to_owned()),
                Outcome::Selected(OptionIdentifier("allow".to_owned()))
            )]
        );

        let settled = reduce(resolved, Event::IntentReceived(resolve("deploy", "allow")));
        assert!(settled.requests.is_empty());
        assert_eq!(Ear::from(&settled).priority, Priority::Routine);
    }

    #[test]
    fn a_question_opens_the_request_panel_by_itself_and_needs_you() {
        let asked = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(question("database", "first")),
        ]);

        assert_eq!(asked.panel, Some(PanelForm::Request));
        assert_eq!(
            asked.shown_request,
            Some(RequestIdentifier("database".to_owned()))
        );
        assert!(asked.has_panel_opened_by_itself);
        assert_eq!(Ear::from(&asked).priority, Priority::NeedsYou);
        assert_eq!(
            PendingRequest::all(&asked)[0].description(),
            "Which database should I use?"
        );
        assert_eq!(asked.cue.map(|cue| cue.kind), Some(ToastKind::NeedsYou));
    }

    #[test]
    fn answering_a_question_takes_one_of_its_options_and_approves_nothing() {
        let asked = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(question("database", "first")),
        ]);

        for ignored in [resolve("database", "allow"), resolve("database", "4")] {
            let ignored = Event::IntentReceived(ignored);
            let unchanged = reduce(asked.clone(), ignored.clone());
            assert_eq!(unchanged, asked);
            assert!(outcomes(&asked.requests, &ignored, &unchanged).is_empty());
        }

        let answer = Event::IntentReceived(resolve("database", "2"));
        let answered = reduce(asked.clone(), answer.clone());
        assert!(answered.requests.is_empty());
        assert_eq!(answered.panel, None);
        assert_eq!(answered.tap_count, asked.tap_count);
        assert_eq!(Ear::from(&answered).priority, Priority::Routine);
        assert_eq!(
            outcomes(&asked.requests, &answer, &answered),
            [(
                RequestIdentifier("database".to_owned()),
                Outcome::Selected(OptionIdentifier("2".to_owned()))
            )]
        );
    }

    #[test]
    fn a_question_and_a_permission_wait_their_turn_in_the_order_raised() {
        let asked = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(question("database", "first")),
            Event::RequestRaised(request("tests", "first")),
        ]);

        let Mode::Panel(Panel::Request(shown)) = Mode::from(&asked) else {
            panic!("the request panel is not open");
        };
        assert_eq!(shown.request.identifier.0, "database");
        assert_eq!((shown.position, shown.count), (1, 2));

        let answered = reduce(asked, Event::IntentReceived(resolve("database", "1")));
        assert_eq!(
            answered.shown_request,
            Some(RequestIdentifier("tests".to_owned()))
        );
    }

    #[test]
    fn a_question_its_session_closes_or_its_adapter_withdraws_is_cancelled() {
        let asked = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(question("database", "first")),
        ]);

        for ending in [
            Event::SessionClosed(SessionIdentifier("first".to_owned())),
            Event::RequestWithdrawn(RequestIdentifier("database".to_owned())),
        ] {
            let ended = reduce(asked.clone(), ending.clone());
            assert!(ended.requests.is_empty());
            assert_eq!(
                outcomes(&asked.requests, &ending, &ended),
                [cancelled("database")]
            );
        }
    }

    #[test]
    fn a_pending_request_names_the_agent_that_asked() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "borealis")),
            Event::RequestRaised(request("tests", "second")),
        ]);

        assert_eq!(
            PendingRequest::all(&state),
            [PendingRequest {
                identifier: RequestIdentifier("tests".to_owned()),
                session_identifier: SessionIdentifier("second".to_owned()),
                agent: agent("borealis"),
                source: RequestSource {
                    adapter_name: None,
                    position: None,
                    is_lookalike: true,
                },
                kind: RequestKind::Permission(PermissionRequest {
                    description: Description::read("run the tests"),
                    options: vec![allow_option()],
                    content: None,
                }),
            }]
        );
    }

    #[test]
    fn a_save_that_ended_says_what_is_left_unsaved_and_changes_nothing_else() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
        ]);
        assert!(!working.has_unsaved_configuration());

        let behind = reduce(working.clone(), save_ended(true, false, false));

        assert_eq!(
            behind,
            NotchState {
                has_unsaved_preferences: true,
                ..working.clone()
            }
        );
        assert!(behind.has_unsaved_configuration());
        assert!(reduce(behind.clone(), save_ended(false, true, false)).has_unsaved_configuration());
        assert!(reduce(behind.clone(), save_ended(false, false, true)).has_unsaved_configuration());
        assert_eq!(reduce(behind, save_ended(false, false, false)), working);
    }

    #[test]
    fn the_preferences_start_at_the_defaults_of_the_specification() {
        assert_eq!(
            NotchState::default().preferences,
            Preferences {
                opens_at_login: false,
                screen: Screen::BuiltIn,
                hides_in_full_screen: true,
                counts_apps_that_fill_the_screen: false,
                hides_until_needed: false,
                scheme: Scheme::System,
                accent: Accent::Bloom,
                plays_needs_you_sound: true,
                plays_failed_sound: true,
                plays_done_sound: false,
                plays_haptics: true,
                done_threshold: DoneThreshold::Any,
                limit_threshold: LimitThreshold::Off,
                asks_command_lines_for_limits: false,
                command_shortcut: Shortcut {
                    key: "Space".to_owned(),
                    holds_command: false,
                    holds_control: false,
                    holds_option: true,
                    holds_shift: false,
                },
                checks_for_updates: false,
                shows_what_requests_would_do: true,
                shows_what_sessions_changed: true,
                peek_grouping: PeekGrouping::Agent,
            }
        );
    }

    #[test]
    fn changing_a_preference_leaves_everything_else_as_it_was() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
        ]);
        let change = Event::IntentReceived(Intent::ChangePreference(PreferenceChange::Scheme(
            Scheme::Dark,
        )));

        let changed = reduce(working.clone(), change.clone());

        assert_eq!(
            changed,
            NotchState {
                preferences: Preferences {
                    scheme: Scheme::Dark,
                    ..Preferences::default()
                },
                ..working.clone()
            }
        );
        assert!(outcomes(&working.requests, &change, &changed).is_empty());
    }

    #[test]
    fn every_change_sets_its_own_preference() {
        let changed = apply(
            [
                PreferenceChange::OpensAtLogin(true),
                PreferenceChange::Screen(Screen::Main),
                PreferenceChange::HidesInFullScreen(false),
                PreferenceChange::CountsAppsThatFillTheScreen(true),
                PreferenceChange::HidesUntilNeeded(true),
                PreferenceChange::Scheme(Scheme::Light),
                PreferenceChange::Accent(Accent::Graphite),
                PreferenceChange::PlaysNeedsYouSound(false),
                PreferenceChange::PlaysFailedSound(false),
                PreferenceChange::PlaysDoneSound(true),
                PreferenceChange::PlaysHaptics(false),
                PreferenceChange::DoneThreshold(DoneThreshold::TwoMinutes),
                PreferenceChange::LimitThreshold(LimitThreshold::Ninety),
                PreferenceChange::AsksCommandLinesForLimits(true),
                PreferenceChange::CommandShortcut(command_and_shift_with_k()),
                PreferenceChange::ChecksForUpdates(true),
                PreferenceChange::PeekGrouping(PeekGrouping::Project),
            ]
            .map(|change| Event::IntentReceived(Intent::ChangePreference(change))),
        );

        assert_eq!(
            changed.preferences,
            Preferences {
                opens_at_login: true,
                screen: Screen::Main,
                hides_in_full_screen: false,
                counts_apps_that_fill_the_screen: true,
                hides_until_needed: true,
                scheme: Scheme::Light,
                accent: Accent::Graphite,
                plays_needs_you_sound: false,
                plays_failed_sound: false,
                plays_done_sound: true,
                plays_haptics: false,
                done_threshold: DoneThreshold::TwoMinutes,
                limit_threshold: LimitThreshold::Ninety,
                asks_command_lines_for_limits: true,
                command_shortcut: command_and_shift_with_k(),
                checks_for_updates: true,
                shows_what_requests_would_do: true,
                shows_what_sessions_changed: true,
                peek_grouping: PeekGrouping::Project,
            }
        );
    }

    #[test]
    fn a_toast_and_a_request_each_raise_one_cue() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
        ]);
        assert_eq!(working.cue, None);

        let completed = reduce(
            working,
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Completed,
                reason: None,
                at: EpochMilliseconds(0),
            },
        );
        let done = Cue {
            number: 1,
            kind: ToastKind::Done,
        };
        assert_eq!(completed.cue, Some(done));

        let reported_again = reduce(
            completed,
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Completed,
                reason: None,
                at: EpochMilliseconds(0),
            },
        );
        assert_eq!(reported_again.cue, Some(done));

        let asked = reduce(
            reported_again,
            Event::RequestRaised(request("tests", "second")),
        );
        let needs_you = Cue {
            number: 2,
            kind: ToastKind::NeedsYou,
        };
        assert_eq!(asked.cue, Some(needs_you));

        let answered = reduce(asked, Event::IntentReceived(resolve("tests", "allow")));
        assert_eq!(answered.cue, Some(needs_you));
        assert_eq!(answered.tap_count, 1);
    }

    #[test]
    fn approving_a_request_is_counted_and_leaves_the_cue_alone() {
        let asked = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request_with_two_options("tests", "first")),
            Event::RequestRaised(request_with_two_options("deploy", "first")),
        ]);
        let needs_you = Cue {
            number: 1,
            kind: ToastKind::NeedsYou,
        };
        assert_eq!(asked.cue, Some(needs_you));

        let rejected = reduce(asked, Event::IntentReceived(resolve("tests", "reject")));
        assert_eq!(rejected.requests.len(), 1);
        assert_eq!(rejected.tap_count, 0);

        let unknown = reduce(rejected, Event::IntentReceived(resolve("tests", "allow")));
        assert_eq!(unknown.tap_count, 0);

        let approved = reduce(unknown, Event::IntentReceived(resolve("deploy", "allow")));
        assert!(approved.requests.is_empty());
        assert_eq!(approved.tap_count, 1);
        assert_eq!(approved.cue, Some(needs_you));

        let done_at_once = reduce(approved, updated("first", SessionStatus::Completed));
        assert_eq!(done_at_once.cue, Some(needs_you));
    }

    #[test]
    fn the_pointer_that_opens_peek_taps_once_and_a_panel_it_brings_back_does_not() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
        ]);

        let peeking = reduce(working.clone(), Event::IntentReceived(Intent::RestPointer));
        assert_eq!(peeking.panel, Some(PanelForm::Peek));
        assert_eq!(peeking.tap_count, 1);
        assert_eq!(peeking.cue, None);

        let rested_again = reduce(peeking, Event::IntentReceived(Intent::RestPointer));
        assert_eq!(rested_again.tap_count, 1);

        let swiped = reduce(working.clone(), Event::IntentReceived(Intent::OpenPeek));
        assert_eq!(swiped.panel, Some(PanelForm::Peek));
        assert_eq!(swiped.tap_count, 1);
        let closed = reduce(swiped, Event::IntentReceived(Intent::ClosePeek));
        assert_eq!(closed.tap_count, 1);

        let put_off = [
            Event::RequestRaised(request("tests", "first")),
            Event::IntentReceived(Intent::PutOffRequest),
            Event::IntentReceived(Intent::EngagePointer),
            Event::IntentReceived(Intent::RestPointer),
        ]
        .into_iter()
        .fold(working.clone(), reduce);
        assert_eq!(put_off.panel, Some(PanelForm::Request));
        assert_eq!(put_off.tap_count, 0);

        let hidden = [
            Event::IntentReceived(Intent::ChangePreference(
                PreferenceChange::HidesUntilNeeded(true),
            )),
            Event::IntentReceived(Intent::RestPointer),
        ]
        .into_iter()
        .fold(working, reduce);
        assert_eq!(hidden.panel, None);
        assert_eq!(hidden.tap_count, 0);
    }

    #[test]
    fn allowing_always_is_an_approval_and_rejecting_always_is_not() {
        let always = |identifier: &str, kind: PermissionOptionKind| PermissionOption {
            identifier: OptionIdentifier(identifier.to_owned()),
            name: identifier.to_owned(),
            kind,
            takes_note: false,
        };
        let asked = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(Request {
                identifier: RequestIdentifier("tests".to_owned()),
                asked_at: EpochMilliseconds(0),
                session_identifier: SessionIdentifier("first".to_owned()),
                kind: RequestKind::Permission(PermissionRequest {
                    description: Description::read("run the tests"),
                    options: vec![
                        always("always", PermissionOptionKind::AllowAlways),
                        always("never", PermissionOptionKind::RejectAlways),
                    ],
                    content: None,
                }),
            }),
        ]);

        let rejected = reduce(
            asked.clone(),
            Event::IntentReceived(resolve("tests", "never")),
        );
        assert_eq!(rejected.tap_count, 0);

        let approved = reduce(asked, Event::IntentReceived(resolve("tests", "always")));
        assert_eq!(approved.tap_count, 1);
    }

    #[test]
    fn a_session_done_sooner_than_the_threshold_raises_no_toast_and_no_cue() {
        for (threshold, worked_seconds, is_said) in [
            (DoneThreshold::Any, 1, true),
            (DoneThreshold::HalfAMinute, 29, false),
            (DoneThreshold::OneMinute, 59, false),
            (DoneThreshold::OneMinute, 60, true),
            (DoneThreshold::TwoMinutes, 600, true),
            (DoneThreshold::FiveMinutes, 299, false),
            (DoneThreshold::FiveMinutes, 300, true),
        ] {
            let done = apply([
                Event::IntentReceived(Intent::ChangePreference(PreferenceChange::DoneThreshold(
                    threshold,
                ))),
                Event::AgentAnnounced(agent("aurora")),
                Event::SessionStarted(session("first", "aurora")),
                updated_at("first", SessionStatus::Completed, worked_seconds * 1000),
            ]);

            assert_eq!(done.toasts.len(), usize::from(is_said), "{threshold:?}");
            assert_eq!(done.cue.is_some(), is_said, "{threshold:?}");
            assert_eq!(done.sessions[0].status, SessionStatus::Completed);
        }
    }

    #[test]
    fn the_threshold_counts_the_whole_turn_and_leaves_failures_and_waits_alone() {
        let threshold = Event::IntentReceived(Intent::ChangePreference(
            PreferenceChange::DoneThreshold(DoneThreshold::FiveMinutes),
        ));
        let started = [
            threshold,
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
        ];

        for status in [SessionStatus::Failed, SessionStatus::Waiting] {
            let quick = apply(
                started
                    .clone()
                    .into_iter()
                    .chain([updated_at("first", status, 1000)]),
            );
            assert_eq!(quick.toasts.len(), 1, "{status:?}");
        }

        let after_a_wait = apply(started.clone().into_iter().chain([
            updated_at("first", SessionStatus::Waiting, 1000),
            Event::SignalReceived(Signal::ToastElapsed(ToastIdentifier(1))),
            updated_at("first", SessionStatus::Completed, 2000),
        ]));
        assert!(after_a_wait.toasts.is_empty());

        let next_turn = apply(started.clone().into_iter().chain([
            updated_at("first", SessionStatus::Completed, 400_000),
            Event::SignalReceived(Signal::ToastElapsed(ToastIdentifier(1))),
            updated_at("first", SessionStatus::Working, 500_000),
            updated_at("first", SessionStatus::Completed, 510_000),
        ]));
        assert!(next_turn.toasts.is_empty());

        let long_with_a_wait = apply(started.into_iter().chain([
            updated_at("first", SessionStatus::Waiting, 600_000),
            Event::SignalReceived(Signal::ToastElapsed(ToastIdentifier(1))),
            updated_at("first", SessionStatus::Working, 601_000),
            updated_at("first", SessionStatus::Completed, 602_000),
        ]));
        assert_eq!(long_with_a_wait.toasts.len(), 1);
    }

    #[test]
    fn what_raises_no_toast_raises_no_cue() {
        let hidden = apply([
            Event::IntentReceived(Intent::ChangePreference(
                PreferenceChange::HidesUntilNeeded(true),
            )),
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Completed,
                reason: None,
                at: EpochMilliseconds(0),
            },
            Event::RequestRaised(request("tests", "unknown")),
        ]);

        assert_eq!(hidden.cue, None);
    }

    #[test]
    fn a_session_whose_waiting_toast_is_queued_asks_with_a_cue_once_the_hold_is_over() {
        let queued = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::IntentReceived(Intent::RestPointer),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Waiting,
                reason: None,
                at: EpochMilliseconds(0),
            },
            Event::SignalReceived(Signal::CueElapsed(1)),
        ]);
        assert_eq!(queued.toasts.len(), 1);
        assert_eq!(queued.panel, Some(PanelForm::Peek));

        let asked = reduce(queued, Event::RequestRaised(request("tests", "first")));
        assert_eq!(
            asked.cue,
            Some(Cue {
                number: 2,
                kind: ToastKind::NeedsYou,
            })
        );
    }

    #[test]
    fn a_session_that_waits_and_asks_at_once_raises_one_cue() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Waiting,
                reason: None,
                at: EpochMilliseconds(0),
            },
        ]);
        let said = waiting.toasts[0].identifier;

        let asked_at_once = reduce(
            waiting.clone(),
            Event::RequestRaised(request("tests", "first")),
        );
        assert_eq!(asked_at_once.cue.map(|cue| cue.number), Some(1));

        let asked_later = [
            Event::SignalReceived(Signal::ToastElapsed(said)),
            Event::SignalReceived(Signal::CueElapsed(1)),
            Event::RequestRaised(request("tests", "first")),
        ]
        .into_iter()
        .fold(waiting, reduce);
        assert_eq!(asked_later.cue.map(|cue| cue.number), Some(2));
    }

    #[test]
    fn several_things_in_a_row_raise_one_cue_until_the_app_says_it_elapsed() {
        let all_sounds = [
            Event::IntentReceived(Intent::ChangePreference(PreferenceChange::PlaysDoneSound(
                true,
            ))),
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::SessionStarted(session("third", "aurora")),
            Event::SessionStarted(session("fourth", "aurora")),
        ];
        let both_done = apply(all_sounds.into_iter().chain([
            updated("first", SessionStatus::Completed),
            updated("second", SessionStatus::Completed),
        ]));
        assert_eq!(both_done.toasts.len(), 2);
        assert_eq!(both_done.cue, said(1, ToastKind::Done));

        let failed = reduce(both_done, updated("third", SessionStatus::Failed));
        assert_eq!(failed.cue, said(2, ToastKind::Failed));

        let done_after_the_failure = reduce(failed, updated("fourth", SessionStatus::Completed));
        assert_eq!(done_after_the_failure.cue, said(2, ToastKind::Failed));

        let still_held = [
            Event::SignalReceived(Signal::CueElapsed(1)),
            updated("fourth", SessionStatus::Failed),
        ]
        .into_iter()
        .fold(done_after_the_failure.clone(), reduce);
        assert_eq!(still_held.cue, said(2, ToastKind::Failed));

        let elapsed = [
            Event::SignalReceived(Signal::CueElapsed(2)),
            updated("fourth", SessionStatus::Failed),
        ]
        .into_iter()
        .fold(done_after_the_failure, reduce);
        assert_eq!(elapsed.cue, said(3, ToastKind::Failed));
    }

    #[test]
    fn requests_in_a_row_raise_one_cue_also_under_another_panel() {
        let asked_twice = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::SessionStarted(session("third", "aurora")),
            Event::IntentReceived(Intent::RestPointer),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "second")),
        ]);
        assert_eq!(asked_twice.cue, said(1, ToastKind::NeedsYou));

        let asked_later = [
            Event::SignalReceived(Signal::CueElapsed(1)),
            Event::RequestRaised(request("release", "third")),
        ]
        .into_iter()
        .fold(asked_twice, reduce);
        assert_eq!(asked_later.cue, said(2, ToastKind::NeedsYou));
    }

    #[test]
    fn a_held_cue_gives_way_only_to_a_sound_the_user_would_miss() {
        let started = [
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
        ];
        let silent_done_then_failure = apply(started.clone().into_iter().chain([
            updated("first", SessionStatus::Completed),
            updated("second", SessionStatus::Failed),
        ]));
        assert_eq!(silent_done_then_failure.cue, said(2, ToastKind::Failed));

        let failure_then_silent_request = apply(
            [Event::IntentReceived(Intent::ChangePreference(
                PreferenceChange::PlaysNeedsYouSound(false),
            ))]
            .into_iter()
            .chain(started.clone())
            .chain([
                updated("first", SessionStatus::Failed),
                Event::RequestRaised(request("tests", "second")),
            ]),
        );
        assert_eq!(failure_then_silent_request.cue, said(1, ToastKind::Failed));

        let silent_request_then_failure = apply(
            [Event::IntentReceived(Intent::ChangePreference(
                PreferenceChange::PlaysNeedsYouSound(false),
            ))]
            .into_iter()
            .chain(started)
            .chain([
                Event::RequestRaised(request("tests", "second")),
                updated("first", SessionStatus::Failed),
            ]),
        );
        assert_eq!(silent_request_then_failure.cue, said(2, ToastKind::Failed));
    }

    #[test]
    fn a_session_an_adapter_announces_already_finished_raises_no_toast_and_no_cue() {
        for status in [SessionStatus::Completed, SessionStatus::Failed] {
            let announced = apply([
                Event::AgentAnnounced(agent("aurora")),
                Event::SessionStarted(Session {
                    status,
                    ..session("first", "aurora")
                }),
            ]);

            assert!(announced.toasts.is_empty(), "{status:?}");
            assert_eq!(announced.cue, None, "{status:?}");
            assert_eq!(Ear::from(&announced).tiles, [agent("aurora")]);
        }
    }

    #[test]
    fn a_request_that_cannot_be_shown_raises_no_cue() {
        let asked = apply([
            Event::SessionStarted(session("first", "unannounced")),
            Event::RequestRaised(request("tests", "first")),
        ]);

        assert_eq!(asked.requests.len(), 1);
        assert_eq!(asked.cue, None);
    }

    fn command_and_shift_with_k() -> Shortcut {
        Shortcut {
            key: "K".to_owned(),
            holds_command: true,
            holds_control: false,
            holds_option: false,
            holds_shift: true,
        }
    }

    fn save_ended(
        has_unsaved_preferences: bool,
        has_unsaved_adapters: bool,
        has_unsaved_plugins: bool,
    ) -> Event {
        Event::ConfigurationSaveEnded {
            has_unsaved_preferences,
            has_unsaved_adapters,
            has_unsaved_plugins,
        }
    }

    fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
        events.into_iter().fold(NotchState::default(), reduce)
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

    fn said(number: u64, kind: ToastKind) -> Option<Cue> {
        Some(Cue { number, kind })
    }

    fn request_with_two_options(identifier: &str, session_identifier: &str) -> Request {
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            asked_at: EpochMilliseconds(0),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Permission(PermissionRequest {
                description: Description::read("run the tests"),
                options: vec![
                    allow_option(),
                    PermissionOption {
                        identifier: OptionIdentifier("reject".to_owned()),
                        name: "Reject".to_owned(),
                        kind: PermissionOptionKind::RejectOnce,
                        takes_note: false,
                    },
                ],
                content: None,
            }),
        }
    }

    fn updated(session_identifier: &str, status: SessionStatus) -> Event {
        updated_at(session_identifier, status, 0)
    }

    fn updated_at(session_identifier: &str, status: SessionStatus, at: u64) -> Event {
        Event::SessionUpdated {
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            status,
            reason: None,
            at: EpochMilliseconds(at),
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

    fn request(identifier: &str, session_identifier: &str) -> Request {
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            asked_at: EpochMilliseconds(0),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Permission(PermissionRequest {
                description: Description::read("run the tests"),
                options: vec![allow_option()],
                content: None,
            }),
        }
    }

    fn allow_option() -> PermissionOption {
        PermissionOption {
            identifier: OptionIdentifier("allow".to_owned()),
            name: "Allow".to_owned(),
            kind: PermissionOptionKind::AllowOnce,
            takes_note: false,
        }
    }

    fn question(identifier: &str, session_identifier: &str) -> Request {
        let options = ["Postgres", "SQLite", "Keep the files"]
            .into_iter()
            .enumerate()
            .map(|(index, name)| QuestionOption {
                identifier: OptionIdentifier((index + 1).to_string()),
                name: name.to_owned(),
            })
            .collect();
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            asked_at: EpochMilliseconds(0),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Question(
                Question::new("Which database should I use?".to_owned(), options, false)
                    .and_then(|asked| {
                        QuestionRequest::new("Which database should I use?".to_owned(), vec![asked])
                    })
                    .expect("three named options can be answered"),
            ),
        }
    }

    fn resolve(request_identifier: &str, option_identifier: &str) -> Intent {
        Intent::ResolveRequest {
            request_identifier: RequestIdentifier(request_identifier.to_owned()),
            option_identifier: OptionIdentifier(option_identifier.to_owned()),
        }
    }

    fn cancelled(request_identifier: &str) -> (RequestIdentifier, Outcome) {
        (
            RequestIdentifier(request_identifier.to_owned()),
            Outcome::Cancelled,
        )
    }
}
