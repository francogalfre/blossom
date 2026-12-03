mod aside;
mod cue;
mod ear;
mod introduction;
mod panel;
mod pending;
mod renaming;
mod selection;
mod source;
mod subject;
mod toast;

pub use aside::PutAside;
pub use cue::Cue;
pub use ear::Ear;
pub use introduction::IntroductionStep;
pub use panel::PanelForm;
pub use pending::PendingRequest;
pub use renaming::Renaming;
pub use selection::PeekSelection;
pub use source::RequestSource;
pub use subject::InboxSubject;
pub use toast::{Toast, ToastIdentifier, ToastKind, ToastSubject};

use std::sync::Arc;

use blossom_domain::agent::{AgentIdentifier, AgentIdentity};
use blossom_domain::priority::Priority;
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Session, SessionIdentifier};
use blossom_domain::time::EpochMilliseconds;

use crate::acting::ActingState;
use crate::adapter::Adapter;
use crate::catalog::CatalogState;
use crate::connection::ConnectionState;
use crate::fresh::NewSessionForm;
use crate::limits::AgentLimits;
use crate::package::{PackageState, PackageTrust};
use crate::plugin::PluginRegistry;
use crate::preferences::Preferences;
use crate::project::{Project, ProjectName};
use crate::updates::UpdateConditions;
use crate::worktree::WorktreeState;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotchState {
    pub agents: Vec<AgentIdentity>,
    pub sessions: Vec<Arc<Session>>,
    pub dismissed_sessions: Vec<Arc<Session>>,
    pub requests: Vec<Request>,
    pub preferences: Preferences,
    pub adapters: Vec<Adapter>,
    pub minted_adapter_count: u64,
    pub has_unsaved_preferences: bool,
    pub has_unsaved_adapters: bool,
    pub has_unsaved_plugins: bool,
    pub toasts: Vec<Toast>,
    pub issued_toast_count: u64,
    pub cue: Option<Cue>,
    pub is_cue_held: bool,
    pub tap_count: u64,
    pub told_automation_refusals: Vec<String>,
    pub panel: Option<PanelForm>,
    pub has_panel_opened_by_itself: bool,
    pub has_panel_opened_from_the_command_bar: bool,
    pub waiting_requests: Vec<RequestIdentifier>,
    pub shown_request: Option<RequestIdentifier>,
    pub peek_selection: Option<PeekSelection>,
    pub inbox_selection: Option<InboxSubject>,
    pub returns_to_the_inbox: bool,
    pub covered_by_the_menu: Option<PanelForm>,
    pub put_aside: Vec<PutAside>,
    pub latest_moment: EpochMilliseconds,
    pub open_projects: Vec<Project>,
    pub unfolded_projects: Vec<ProjectName>,
    pub renaming: Option<Renaming>,
    pub introduction: Option<IntroductionStep>,
    pub is_full_screen_application_in_front: bool,
    pub is_screen_filling_application_in_front: bool,
    pub is_pointer_over_the_toast: bool,
    pub plugins: PluginRegistry,
    pub catalog: CatalogState,
    pub connections: ConnectionState,
    pub packages: PackageState,
    pub update_conditions: Option<UpdateConditions>,
    pub acting: ActingState,
    pub worktrees: WorktreeState,
    pub limits: Vec<AgentLimits>,
    pub change_readers: Vec<AgentIdentifier>,
}

impl NotchState {
    pub fn package_trust(&self) -> PackageTrust {
        self.packages.trust(
            self.plugins
                .revoked
                .iter()
                .map(|revocation| revocation.digest.clone())
                .collect(),
        )
    }

    pub fn has_unsaved_configuration(&self) -> bool {
        self.has_unsaved_preferences || self.has_unsaved_adapters || self.has_unsaved_plugins
    }

    pub fn is_pending(&self, request_identifier: &RequestIdentifier) -> bool {
        self.requests
            .iter()
            .any(|request| &request.identifier == request_identifier)
    }

    pub fn new_session_form(&self) -> Option<&NewSessionForm> {
        match &self.panel {
            Some(PanelForm::NewSession(form)) => Some(form),
            _ => None,
        }
    }

    pub fn session(&self, session_identifier: &SessionIdentifier) -> Option<&Session> {
        self.sessions
            .iter()
            .find(|session| &session.identifier == session_identifier)
            .map(Arc::as_ref)
    }

    pub fn known_session_mut(
        &mut self,
        session_identifier: &SessionIdentifier,
    ) -> Option<&mut Session> {
        self.sessions
            .iter_mut()
            .chain(&mut self.dismissed_sessions)
            .find(|session| &session.identifier == session_identifier)
            .map(Arc::make_mut)
    }

    pub fn agent_of(&self, session: &Session) -> Option<&AgentIdentity> {
        self.agents
            .iter()
            .find(|agent| agent.identifier == session.agent_identifier)
    }

    pub fn asks(&self, session_identifier: &SessionIdentifier) -> bool {
        self.requests
            .iter()
            .any(|request| &request.session_identifier == session_identifier)
    }

    pub fn priority_of(&self, session: &Session) -> Priority {
        if self.asks(&session.identifier) {
            Priority::NeedsYou
        } else {
            session.status.priority()
        }
    }

    pub fn can_be_dismissed(&self, session: &Session) -> bool {
        session.status.is_finished() && !self.asks(&session.identifier)
    }

    pub fn priority(&self) -> Priority {
        if !self.requests.is_empty() {
            return Priority::NeedsYou;
        }
        self.sessions
            .iter()
            .map(|session| session.status.priority())
            .max()
            .unwrap_or(Priority::Routine)
    }

    pub fn is_concealed(&self) -> bool {
        let counts_the_app_that_fills_the_screen =
            self.preferences.counts_apps_that_fill_the_screen
                && self.is_screen_filling_application_in_front;
        let hides_behind_full_screen = self.preferences.hides_in_full_screen
            && (self.is_full_screen_application_in_front || counts_the_app_that_fills_the_screen);
        let hides = self.preferences.hides_until_needed || hides_behind_full_screen;
        hides && self.priority() < Priority::Failed
    }
}
