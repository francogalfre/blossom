use blossom_application::acting::Capabilities;
use blossom_application::adapter::{AdapterIdentifier, MOST_AGENTS, StopReason};
use blossom_application::event::Event;
use blossom_application::limits::{LimitWindow, LimitsReading, LimitsSource};
use blossom_domain::address::WebAddress;
use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    Description, MOST_OPTIONS, MOST_QUESTIONS, OptionIdentifier, PermissionOption,
    PermissionOptionKind, PermissionRequest, Question, QuestionOption, QuestionRequest, Request,
    RequestIdentifier, RequestKind,
};
use blossom_domain::session::{
    Activity, Output, PlanEntry, Progress, Session, SessionIdentifier, SessionStatus, Stage,
    StepStatus,
};
use blossom_domain::time::EpochMilliseconds;
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::elicitation::{ElicitationMode, ElicitationRequest};
use blossom_protocol::initialize::{AgentManifest, InitializeResult};
use blossom_protocol::limits::{self, LimitsResult};
use blossom_protocol::message::{AdapterMessage, AdapterNotification, AdapterRequest};
use blossom_protocol::permission;
use blossom_protocol::session::{self, SessionChange};

use super::content::content_of;
use super::line::{LONGEST_LINE, one_line};
use super::place::terminal_of;
use super::reply::Reply;
use super::terminal::printed;
use crate::logo::drawable;

const LONGEST_LABEL: usize = 40;
const KEPT_LABEL_COUNT: usize = 4;
const KEPT_ENTRY_COUNT: usize = 50;
const LONGEST_OPTION_NAME: usize = 40;
const LONGEST_NAME: usize = 40;
const LONGEST_PROPERTY_NAME: usize = 128;

pub(super) fn translate(
    adapter_identifier: &AdapterIdentifier,
    message: AdapterMessage,
    remember: impl FnOnce(u64, Reply) -> RequestIdentifier,
    find: impl FnOnce(u64) -> Option<RequestIdentifier>,
    refuse: impl FnOnce(u64, Reply),
    now: EpochMilliseconds,
) -> Result<Vec<Event>, StopReason> {
    match message {
        AdapterMessage::Response(response) => announce(adapter_identifier, response.result),
        AdapterMessage::Notification(notification) => Ok(match notification.call {
            AdapterNotification::SessionStarted(started) => {
                let session_identifier = SessionIdentifier(started.session_identifier);
                vec![
                    Event::SessionStarted(Session {
                        identifier: session_identifier.clone(),
                        agent_identifier: AgentIdentifier(started.agent_identifier),
                        status: SessionStatus::Working,
                        title: None,
                        branch: None,
                        project: None,
                        reason: None,
                        since: now,
                        turn_began: now,
                        activity: None,
                        stages: Vec::new(),
                        web_address: started.web_address.as_deref().and_then(WebAddress::parse),
                        terminal: None,
                        context: Vec::new(),
                        given_title: None,
                        running_subagents: 0,
                        changes: None,
                        steps: Vec::new(),
                        output: Output::default(),
                    }),
                    Event::SessionClaimed {
                        adapter_identifier: adapter_identifier.clone(),
                        session_identifier,
                    },
                ]
            }
            AdapterNotification::SessionUpdate(update) => {
                let session_identifier = SessionIdentifier(update.session_identifier);
                match update.update {
                    SessionChange::StatusUpdate { status, reason } => {
                        vec![Event::SessionUpdated {
                            session_identifier,
                            status: session_status(status),
                            reason: reason.as_deref().and_then(line),
                            at: now,
                        }]
                    }
                    SessionChange::ActivityUpdate { activity, progress } => {
                        vec![Event::SessionActed {
                            session_identifier,
                            activity: line(&activity).map(|description| Activity {
                                description,
                                progress: progress.and_then(|progress| {
                                    Progress::new(progress.completed, progress.total)
                                }),
                            }),
                        }]
                    }
                    SessionChange::SessionInfoUpdate {
                        title,
                        branch,
                        project,
                        terminal,
                    } => {
                        let placed =
                            terminal
                                .and_then(terminal_of)
                                .map(|terminal| Event::SessionPlaced {
                                    session_identifier: session_identifier.clone(),
                                    terminal,
                                });
                        described(&session_identifier, title, branch, project)
                            .into_iter()
                            .chain(placed)
                            .collect()
                    }
                    SessionChange::StagesUpdate { stages } => vec![Event::StagesUpdated {
                        session_identifier,
                        stages: stages.into_iter().map(stage).collect(),
                    }],
                    SessionChange::SubagentsUpdate { running } => {
                        vec![Event::SubagentsCounted {
                            session_identifier,
                            running,
                        }]
                    }
                    SessionChange::ContextUpdate { context } => {
                        vec![Event::SessionContextChanged {
                            session_identifier,
                            context: context
                                .iter()
                                .filter_map(|label| one_line(label, LONGEST_LABEL))
                                .take(KEPT_LABEL_COUNT)
                                .collect(),
                        }]
                    }
                    SessionChange::Plan { entries } => vec![Event::SessionPlanned {
                        session_identifier,
                        entries: planned(entries),
                        at: now,
                    }],
                    SessionChange::OutputUpdate { text } => {
                        let (text, is_cut) = printed(&text);
                        let adds_something = is_cut || !text.is_empty();
                        adds_something
                            .then_some(Event::SessionPrinted {
                                session_identifier,
                                text,
                                is_cut,
                            })
                            .into_iter()
                            .collect()
                    }
                }
            }
            AdapterNotification::SessionClosed(closed) => vec![Event::SessionClosed(
                SessionIdentifier(closed.session_identifier),
            )],
            AdapterNotification::CancelRequest(cancellation) => {
                find(cancellation.request_identifier)
                    .map(Event::RequestWithdrawn)
                    .into_iter()
                    .collect()
            }
        }),
        AdapterMessage::Request(request) => Ok(match request.call {
            AdapterRequest::RequestPermission(permission) => {
                let asked = (permission.options.len() <= MOST_OPTIONS)
                    .then_some(permission.options)
                    .and_then(|options| {
                        options
                            .into_iter()
                            .map(permission_option)
                            .collect::<Option<Vec<_>>>()
                    })
                    .and_then(|options| {
                        PermissionRequest::new(
                            Description::read(&permission.tool_call.title),
                            options,
                        )
                    })
                    .map(|asked| {
                        asked.with_content(content_of(
                            permission.tool_call.kind,
                            permission.tool_call.content,
                        ))
                    });
                match asked {
                    Some(asked) => vec![Event::RequestRaised(Request {
                        identifier: remember(request.id, Reply::Permission),
                        asked_at: now,
                        session_identifier: SessionIdentifier(permission.session_identifier),
                        kind: RequestKind::Permission(asked),
                    })],
                    None => {
                        refuse(request.id, Reply::Permission);
                        Vec::new()
                    }
                }
            }
            AdapterRequest::CreateElicitation(elicitation) => match asked(elicitation) {
                Some((session_identifier, properties, question)) => {
                    vec![Event::RequestRaised(Request {
                        identifier: remember(request.id, Reply::Question { properties }),
                        asked_at: now,
                        session_identifier,
                        kind: RequestKind::Question(question),
                    })]
                }
                None => {
                    refuse(
                        request.id,
                        Reply::Question {
                            properties: Vec::new(),
                        },
                    );
                    Vec::new()
                }
            },
        }),
    }
}

fn announce(
    adapter_identifier: &AdapterIdentifier,
    result: InitializeResult,
) -> Result<Vec<Event>, StopReason> {
    if result.protocol_version != PROTOCOL_VERSION {
        return Err(StopReason::IncompatibleVersion);
    }
    if result.manifest.agents.len() > MOST_AGENTS {
        return Err(StopReason::TooManyAgents);
    }
    let capabilities: Vec<Capabilities> = result
        .manifest
        .agents
        .iter()
        .map(|agent| Capabilities {
            can_start: agent.capabilities.start,
            can_prompt: agent.capabilities.prompt,
            can_cancel: agent.capabilities.cancel,
        })
        .collect();
    let offers: Vec<bool> = result
        .manifest
        .agents
        .iter()
        .map(|agent| agent.changes)
        .collect();
    let agents = result
        .manifest
        .agents
        .into_iter()
        .map(|agent| Some((agent.limits, agent_identity(agent)?)))
        .collect::<Option<Vec<_>>>()
        .ok_or(StopReason::InvalidManifest)?;
    let display_name =
        one_line(&result.manifest.display_name, LONGEST_NAME).ok_or(StopReason::InvalidManifest)?;
    let connected = Event::AdapterConnected {
        adapter_identifier: adapter_identifier.clone(),
        display_name,
        agent_identifiers: agents
            .iter()
            .map(|(_, agent)| agent.identifier.clone())
            .collect(),
    };
    let declarations: Vec<Event> = agents
        .iter()
        .zip(capabilities)
        .filter(|(_, capabilities)| !capabilities.is_none())
        .map(|((_, agent), capabilities)| Event::CapabilitiesDeclared {
            agent_identifier: agent.identifier.clone(),
            capabilities,
        })
        .collect();
    let offered: Vec<Event> = agents
        .iter()
        .zip(offers)
        .filter(|(_, offers)| *offers)
        .map(|((_, agent), _)| Event::ChangesOffered {
            agent_identifier: agent.identifier.clone(),
        })
        .collect();
    Ok(agents
        .into_iter()
        .flat_map(|(limits, agent)| {
            let offered = limits.map(|source| Event::LimitsOffered {
                agent_identifier: agent.identifier.clone(),
                source: match source {
                    limits::LimitsSource::Files => LimitsSource::Files,
                    limits::LimitsSource::Command => LimitsSource::Command,
                },
            });
            [Event::AgentAnnounced(agent)].into_iter().chain(offered)
        })
        .chain([connected])
        .chain(declarations)
        .chain(offered)
        .collect())
}

pub(super) fn reading(result: LimitsResult) -> LimitsReading {
    match result {
        LimitsResult::Read { windows } => LimitsReading::Read(
            windows
                .into_iter()
                .filter_map(|window| {
                    LimitWindow::read(
                        one_line(&window.bucket, LONGEST_NAME)?,
                        window.used_percent.as_f64()?,
                        window.window_minutes,
                        window.resets_at,
                    )
                })
                .collect(),
        ),
        LimitsResult::Unavailable => LimitsReading::Unavailable,
        LimitsResult::Failed => LimitsReading::Failed,
    }
}

fn agent_identity(agent: AgentManifest) -> Option<AgentIdentity> {
    Some(AgentIdentity {
        identifier: AgentIdentifier(agent.agent_identifier),
        display_name: one_line(&agent.display_name, LONGEST_NAME)?,
        appearance: AgentAppearance {
            background: Color::from_hexadecimal(&agent.colors.background).ok()?,
            foreground: Color::from_hexadecimal(&agent.colors.foreground).ok()?,
        },
        logo: agent.logo.and_then(drawable),
    })
}

fn described(
    session_identifier: &SessionIdentifier,
    title: Option<String>,
    branch: Option<String>,
    project: Option<String>,
) -> Vec<Event> {
    let titled = title
        .as_deref()
        .and_then(line)
        .map(|title| Event::SessionTitled {
            session_identifier: session_identifier.clone(),
            title,
        });
    let branched = branch
        .as_deref()
        .and_then(line)
        .map(|branch| Event::SessionBranched {
            session_identifier: session_identifier.clone(),
            branch,
        });
    let named_project =
        project
            .as_deref()
            .and_then(line)
            .map(|project| Event::SessionProjectNamed {
                session_identifier: session_identifier.clone(),
                project,
            });
    titled
        .into_iter()
        .chain(branched)
        .chain(named_project)
        .collect()
}

fn line(text: &str) -> Option<String> {
    one_line(text, LONGEST_LINE)
}

fn planned(entries: Vec<session::PlanEntry>) -> Vec<PlanEntry> {
    let mut kept: Vec<PlanEntry> = entries
        .into_iter()
        .rev()
        .filter_map(|entry| {
            line(&entry.content).map(|content| PlanEntry {
                content,
                status: step_status(entry.status),
            })
        })
        .take(KEPT_ENTRY_COUNT)
        .collect();
    kept.reverse();
    kept
}

fn step_status(status: session::PlanEntryStatus) -> StepStatus {
    match status {
        session::PlanEntryStatus::Pending => StepStatus::Pending,
        session::PlanEntryStatus::InProgress => StepStatus::Working,
        session::PlanEntryStatus::Completed => StepStatus::Completed,
        session::PlanEntryStatus::Failed => StepStatus::Failed,
    }
}

fn session_status(status: session::SessionStatus) -> SessionStatus {
    match status {
        session::SessionStatus::Working => SessionStatus::Working,
        session::SessionStatus::RequiresAction => SessionStatus::Waiting,
        session::SessionStatus::Completed => SessionStatus::Completed,
        session::SessionStatus::Failed => SessionStatus::Failed,
    }
}

fn stage(stage: session::Stage) -> Stage {
    Stage {
        name: stage.name,
        status: crate::stage::status(stage.status),
    }
}

fn asked(
    elicitation: ElicitationRequest,
) -> Option<(SessionIdentifier, Vec<String>, QuestionRequest)> {
    let session_identifier = SessionIdentifier(elicitation.session_identifier?);
    if elicitation.mode != ElicitationMode::Form {
        return None;
    }
    let properties = elicitation.requested_schema?.properties;
    if !(1..=MOST_QUESTIONS).contains(&properties.len()) {
        return None;
    }
    let message = line(&elicitation.message)?;
    let is_single = properties.len() == 1;
    let mut names = Vec::new();
    let mut questions = Vec::new();
    for (name, property) in properties {
        let property = property?;
        if name.chars().count() > LONGEST_PROPERTY_NAME {
            return None;
        }
        let text = if is_single {
            message.clone()
        } else {
            line(property.title.as_deref()?)?
        };
        let choices: Vec<(String, String)> = match (property.titled, property.untitled) {
            (Some(titled), None) => titled
                .into_iter()
                .map(|choice| (choice.value, choice.title))
                .collect(),
            (None, Some(untitled)) => untitled
                .into_iter()
                .map(|value| (value.clone(), value))
                .collect(),
            (None, None) => Vec::new(),
            _ => return None,
        };
        if choices.len() > MOST_OPTIONS {
            return None;
        }
        let takes_text = property.takes_text || choices.is_empty();
        let options = choices
            .into_iter()
            .map(|(value, title)| {
                Some(QuestionOption {
                    identifier: OptionIdentifier(value),
                    name: one_line(&title, LONGEST_OPTION_NAME)?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        questions.push(Question::new(text, options, takes_text)?);
        names.push(name);
    }
    let question = QuestionRequest::new(message, questions)?;
    Some((session_identifier, names, question))
}

fn permission_option(option: permission::PermissionOption) -> Option<PermissionOption> {
    Some(PermissionOption {
        identifier: OptionIdentifier(option.option_identifier),
        name: one_line(&option.name, LONGEST_OPTION_NAME)?,
        takes_note: option.takes_note,
        kind: match option.kind {
            permission::PermissionOptionKind::AllowOnce => PermissionOptionKind::AllowOnce,
            permission::PermissionOptionKind::AllowAlways => PermissionOptionKind::AllowAlways,
            permission::PermissionOptionKind::RejectOnce => PermissionOptionKind::RejectOnce,
            permission::PermissionOptionKind::RejectAlways => PermissionOptionKind::RejectAlways,
        },
    })
}

#[cfg(test)]
mod tests {
    use blossom_domain::logo::Logo;
    use blossom_domain::request::ContentBody;
    use blossom_domain::session::{StageStatus, Terminal};

    use super::*;

    #[test]
    fn a_logo_from_the_catalog_reaches_the_identity() {
        assert_eq!(
            announced_logo(r#"{"catalog":"claude"}"#),
            Some(Logo::Catalog("claude".to_owned()))
        );
    }

    #[test]
    fn a_logo_the_adapter_sends_reaches_the_identity() {
        assert_eq!(
            announced_logo(r#"{"path":"M2 2h20v20H2z"}"#),
            Some(Logo::Path("M2 2h20v20H2z".to_owned()))
        );
    }

    #[test]
    fn an_agent_without_a_logo_is_announced_without_one() {
        let events = announce_agent("");

        assert_eq!(logo_of(&events), None);
    }

    #[test]
    fn a_logo_that_is_not_path_data_is_dropped_and_the_agent_stays() {
        assert_eq!(
            announced_logo(r#"{"path":"<svg onload=\"alert(1)\"/>"}"#),
            None
        );
    }

    #[test]
    fn a_logo_with_a_name_that_is_not_one_word_is_dropped_and_the_agent_stays() {
        assert_eq!(announced_logo(r#"{"catalog":"../claude"}"#), None);
    }

    #[test]
    fn a_logo_in_a_form_the_host_does_not_know_is_dropped_and_the_agent_stays() {
        assert_eq!(
            announced_logo(r#"{"url":"https://example.com/logo.svg"}"#),
            None
        );
        assert_eq!(announced_logo("7"), None);
    }

    #[test]
    fn a_logo_in_both_forms_at_once_is_dropped_and_the_agent_stays() {
        assert_eq!(
            announced_logo(r#"{"catalog":"claude","path":"M2 2h20v20H2z"}"#),
            None
        );
    }

    #[test]
    fn a_session_starts_working_at_the_moment_the_host_hears_of_it() {
        let events = notify(
            r#""method":"session/started","params":{"sessionId":"first","agentId":"aurora"}"#,
        );

        assert_eq!(
            events.first(),
            Some(&Event::SessionStarted(Session {
                identifier: SessionIdentifier("first".to_owned()),
                agent_identifier: AgentIdentifier("aurora".to_owned()),
                status: SessionStatus::Working,
                title: None,
                branch: None,
                project: None,
                reason: None,
                since: EpochMilliseconds(7),
                turn_began: EpochMilliseconds(7),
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
            }))
        );
    }

    #[test]
    fn a_status_carries_its_reason_and_its_moment() {
        let events = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"failed","reason":"\nthe build\u202e broke "}}"#,
        );
        let without_a_reason = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"failed","reason":"\u3164"}}"#,
        );

        assert_eq!(
            events,
            [Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Failed,
                reason: Some("the build broke".to_owned()),
                at: EpochMilliseconds(7),
            }]
        );
        assert_eq!(
            without_a_reason,
            [Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Failed,
                reason: None,
                at: EpochMilliseconds(7),
            }]
        );
    }

    #[test]
    fn a_session_is_titled_only_when_the_update_carries_a_title() {
        let titled = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"session_info_update","title":"Refactor\tthe reducer\n"}}"#,
        );
        let untitled = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"session_info_update"}}"#,
        );
        let blank = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"session_info_update","title":" \u200b\u2800 "}}"#,
        );

        assert_eq!(
            titled,
            [Event::SessionTitled {
                session_identifier: SessionIdentifier("first".to_owned()),
                title: "Refactor the reducer".to_owned(),
            }]
        );
        assert!(untitled.is_empty());
        assert!(blank.is_empty());
    }

    #[test]
    fn a_session_takes_the_branch_of_its_update_next_to_its_title() {
        let both = notify(
            r#""method":"session/update","params":{"sessionId":"run","update":{"sessionUpdate":"session_info_update","title":"CI","branch":"main"}}"#,
        );
        let blank = notify(
            r#""method":"session/update","params":{"sessionId":"run","update":{"sessionUpdate":"session_info_update","title":"CI","branch":" "}}"#,
        );
        let titled = Event::SessionTitled {
            session_identifier: SessionIdentifier("run".to_owned()),
            title: "CI".to_owned(),
        };

        assert_eq!(
            both,
            [
                titled.clone(),
                Event::SessionBranched {
                    session_identifier: SessionIdentifier("run".to_owned()),
                    branch: "main".to_owned(),
                },
            ]
        );
        assert_eq!(blank, [titled]);
    }

    #[test]
    fn a_session_takes_the_project_of_its_update_as_one_line() {
        let named = notify(
            r#""method":"session/update","params":{"sessionId":"run","update":{"sessionUpdate":"session_info_update","title":"ci","project":"blossom\nnotch"}}"#,
        );
        let blank = notify(
            r#""method":"session/update","params":{"sessionId":"run","update":{"sessionUpdate":"session_info_update","project":" "}}"#,
        );

        assert_eq!(
            named,
            [
                Event::SessionTitled {
                    session_identifier: SessionIdentifier("run".to_owned()),
                    title: "ci".to_owned(),
                },
                Event::SessionProjectNamed {
                    session_identifier: SessionIdentifier("run".to_owned()),
                    project: "blossom notch".to_owned(),
                },
            ]
        );
        assert!(blank.is_empty());
    }

    #[test]
    fn a_session_takes_the_terminal_of_its_update_as_far_as_it_passes_the_check() {
        let placed = notify(
            r#""method":"session/update","params":{"sessionId":"run","update":{"sessionUpdate":"session_info_update","terminal":{"device":"/dev/ttys004","bundleIdentifier":"com.apple.Terminal","tmuxSocket":"relative"}}}"#,
        );
        let unusable = notify(
            r#""method":"session/update","params":{"sessionId":"run","update":{"sessionUpdate":"session_info_update","terminal":{"device":"/dev/disk0"}}}"#,
        );

        assert_eq!(
            placed,
            [Event::SessionPlaced {
                session_identifier: SessionIdentifier("run".to_owned()),
                terminal: Terminal {
                    device: Some("/dev/ttys004".to_owned()),
                    bundle_identifier: Some("com.apple.Terminal".to_owned()),
                    ..Terminal::default()
                },
            }]
        );
        assert!(unusable.is_empty());
    }

    #[test]
    fn a_permission_carries_what_it_would_do_and_the_options_that_take_a_note() {
        let line = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "session/request_permission",
            "params": {
                "sessionId": "first",
                "toolCall": {
                    "toolCallId": "plan",
                    "title": "Leave plan mode",
                    "kind": "switch_mode",
                    "content": [{ "type": "content", "content": { "type": "text", "text": "## Plan" } }]
                },
                "options": [
                    { "optionId": "allow", "name": "Approve", "kind": "allow_once" },
                    { "optionId": "reject", "name": "Keep planning", "kind": "reject_once", "takesNote": true }
                ]
            }
        })
        .to_string();
        let events = notified(&line);

        let [Event::RequestRaised(request)] = events.as_slice() else {
            panic!("the permission raised {events:?}");
        };
        let RequestKind::Permission(permission) = &request.kind else {
            panic!("the permission raised {request:?}");
        };
        assert_eq!(
            permission
                .content
                .as_ref()
                .map(|content| content.body().clone()),
            Some(ContentBody::Plan("## Plan".to_owned()))
        );
        assert_eq!(
            permission
                .options
                .iter()
                .map(|option| option.takes_note)
                .collect::<Vec<_>>(),
            [false, true]
        );
    }

    #[test]
    fn an_activity_carries_a_progress_that_makes_sense_and_a_blank_one_withdraws_it() {
        let acting = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"activity_update","activity":"Running the tests","progress":{"completed":118,"total":240}}}"#,
        );
        let blank = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"activity_update","activity":" \u200b\n"}}"#,
        );
        let padded = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"activity_update","activity":"\nCounting ","progress":{"completed":0,"total":0}}}"#,
        );

        let impossible = notify(
            r#""method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"activity_update","activity":"Counting","progress":{"completed":18446744073709551615,"total":1}}}"#,
        );
        let first = SessionIdentifier("first".to_owned());

        assert_eq!(
            acting,
            [Event::SessionActed {
                session_identifier: first.clone(),
                activity: Some(Activity {
                    description: "Running the tests".to_owned(),
                    progress: Progress::new(118, 240),
                }),
            }]
        );
        assert_eq!(
            blank,
            [Event::SessionActed {
                session_identifier: first.clone(),
                activity: None,
            }]
        );
        assert_eq!(
            padded,
            [Event::SessionActed {
                session_identifier: first.clone(),
                activity: Some(Activity {
                    description: "Counting".to_owned(),
                    progress: None,
                }),
            }]
        );
        assert_eq!(
            impossible,
            [Event::SessionActed {
                session_identifier: first,
                activity: Some(Activity {
                    description: "Counting".to_owned(),
                    progress: None,
                }),
            }]
        );
    }

    fn notify(call: &str) -> Vec<Event> {
        notified(&format!(r#"{{"jsonrpc":"2.0",{call}}}"#))
    }

    #[test]
    fn an_agent_that_offers_its_limits_says_how_and_one_the_host_cannot_read_offers_none() {
        let offers = |member: &str| {
            let Ok(events) = answer_to_initialize(1, "#d97757", member) else {
                panic!("the host dropped the adapter");
            };
            events
                .into_iter()
                .filter_map(|event| match event {
                    Event::LimitsOffered { source, .. } => Some(source),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };

        assert_eq!(offers(r#","limits":"files""#), [LimitsSource::Files]);
        assert_eq!(offers(r#","limits":"command""#), [LimitsSource::Command]);
        assert_eq!(offers(r#","limits":"radio""#), []);
        assert_eq!(offers(r#","limits":7"#), []);
        assert_eq!(offers(""), []);
    }

    #[test]
    fn a_manifest_connects_its_adapter_under_its_name_with_its_agents() {
        let events = announce_agent("");

        assert_eq!(
            events.last(),
            Some(&Event::AdapterConnected {
                adapter_identifier: AdapterIdentifier("7".to_owned()),
                display_name: "Fake".to_owned(),
                agent_identifiers: vec![AgentIdentifier("aurora".to_owned())],
            })
        );
    }

    #[test]
    fn each_agent_declares_what_it_can_do_after_its_adapter_connects() {
        let declared = |member: &str| announce_agent(member).get(2).cloned();
        let aurora = || AgentIdentifier("aurora".to_owned());

        assert_eq!(
            declared(r#","capabilities":{"start":true,"cancel":true}"#),
            Some(Event::CapabilitiesDeclared {
                agent_identifier: aurora(),
                capabilities: Capabilities {
                    can_start: true,
                    can_prompt: false,
                    can_cancel: true,
                },
            })
        );
        assert_eq!(declared(r#","capabilities":{"prompt":"always"}"#), None);
        assert_eq!(declared(r#","capabilities":{"prompt":false}"#), None);
    }

    #[test]
    fn another_version_of_the_protocol_stops_the_adapter_and_says_so() {
        assert_eq!(
            answer_to_initialize(2, "#d97757", ""),
            Err(StopReason::IncompatibleVersion)
        );
    }

    #[test]
    fn a_manifest_with_a_color_that_is_not_one_stops_the_adapter_and_says_so() {
        assert_eq!(
            answer_to_initialize(1, "orange", ""),
            Err(StopReason::InvalidManifest)
        );
    }

    #[test]
    fn the_names_of_an_adapter_and_of_its_agents_are_one_line_and_a_blank_one_is_refused() {
        let Ok(events) = introduced(
            "Fake\u{202e}\tadapter",
            "Aurora\u{200b}\n Code and a name far longer than forty characters",
        ) else {
            panic!("the host refused the manifest");
        };
        let [
            Event::AgentAnnounced(agent),
            Event::AdapterConnected { display_name, .. },
        ] = events.as_slice()
        else {
            panic!("the manifest announced {events:?}");
        };

        assert_eq!(display_name, "Fake adapter");
        assert_eq!(
            agent.display_name,
            "Aurora Code and a name far longer than…"
        );
        assert_eq!(
            introduced("\u{2800}\u{200d}", "Aurora Code"),
            Err(StopReason::InvalidManifest)
        );
        assert_eq!(
            introduced("Fake", " \u{202e} "),
            Err(StopReason::InvalidManifest)
        );
    }

    #[test]
    fn the_name_of_an_option_is_one_line_and_a_blank_one_refuses_the_request_at_once() {
        let (events, refused) = permitted("Allow\u{202e}\u{7}\nonce");
        let [Event::RequestRaised(request)] = events.as_slice() else {
            panic!("the request was not raised: {events:?}");
        };
        let RequestKind::Permission(permission) = &request.kind else {
            panic!("the request is not a permission");
        };
        assert_eq!(permission.options[0].name, "Allow once");
        assert_eq!(refused, None);

        for refused_name in ["\u{200b}\t", ""] {
            let (events, refused) = permitted(refused_name);
            assert!(events.is_empty());
            assert_eq!(refused, Some((5, Reply::Permission)));
        }
        let (events, refused) = refused_without_options();
        assert!(events.is_empty());
        assert_eq!(refused, Some((6, Reply::Permission)));
    }

    #[test]
    fn a_manifest_of_more_agents_than_an_adapter_keeps_stops_the_adapter() {
        let manifest = |count: usize| {
            let agents: Vec<_> = (0..count)
                .map(|index| {
                    serde_json::json!({
                        "agentId": format!("agent{index}"),
                        "displayName": format!("Agent {index}"),
                        "colors": { "background": "#d97757", "foreground": "#ffffff" }
                    })
                })
                .collect();
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 0,
                "result": {
                    "protocolVersion": 1,
                    "manifest": { "displayName": "Fake", "agents": agents }
                }
            })
            .to_string()
        };
        let announced = |count: usize| {
            let Ok(message) = serde_json::from_str::<AdapterMessage>(&manifest(count)) else {
                panic!("the host could not read a manifest of {count} agents");
            };
            translate(
                &AdapterIdentifier("7".to_owned()),
                message,
                |_, _| RequestIdentifier(String::new()),
                |_| None,
                |_, _| {},
                EpochMilliseconds(0),
            )
            .map(|events| events.len())
        };

        assert_eq!(announced(MOST_AGENTS), Ok(MOST_AGENTS + 1));
        assert_eq!(announced(MOST_AGENTS + 1), Err(StopReason::TooManyAgents));
    }

    #[test]
    fn a_permission_of_more_options_than_a_panel_holds_or_with_a_long_identifier_is_refused() {
        let options = |identifiers: &[String]| {
            identifiers
                .iter()
                .enumerate()
                .map(|(index, identifier)| {
                    serde_json::json!({
                        "optionId": identifier,
                        "name": format!("Option {index}"),
                        "kind": (["allow_once", "allow_always", "reject_once", "reject_always"]
                            [index % MOST_OPTIONS])
                    })
                })
                .collect::<Vec<_>>()
        };
        let asked = |identifiers: &[String]| {
            let line = serde_json::json!({
                "jsonrpc": "2.0",
                "id": 8,
                "method": "session/request_permission",
                "params": {
                    "sessionId": "first",
                    "toolCall": { "toolCallId": "call", "title": "Run the tests" },
                    "options": options(identifiers)
                }
            })
            .to_string();
            let Ok(message) = serde_json::from_str::<AdapterMessage>(&line) else {
                panic!("the host could not read {line}");
            };
            let mut refused = None;
            let Ok(events) = translate(
                &AdapterIdentifier("7".to_owned()),
                message,
                |_, _| RequestIdentifier("minted".to_owned()),
                |_| None,
                |wire_identifier, reply| refused = Some((wire_identifier, reply)),
                EpochMilliseconds(7),
            ) else {
                panic!("the host dropped the adapter");
            };
            (events.len(), refused)
        };
        let numbered = |count: usize| {
            (0..count)
                .map(|index| index.to_string())
                .collect::<Vec<_>>()
        };

        assert_eq!(asked(&numbered(MOST_OPTIONS)), (1, None));
        assert_eq!(
            asked(&numbered(MOST_OPTIONS + 1)),
            (0, Some((8, Reply::Permission)))
        );
        assert_eq!(asked(&["x".repeat(128)]), (1, None));
        assert_eq!(asked(&["x".repeat(129)]), (0, Some((8, Reply::Permission))));
        assert_eq!(
            asked(&["same".to_owned(), "same".to_owned()]),
            (0, Some((8, Reply::Permission)))
        );
    }

    fn introduced(adapter_name: &str, agent_name: &str) -> Result<Vec<Event>, StopReason> {
        let response = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 0,
            "result": {
                "protocolVersion": 1,
                "manifest": {
                    "displayName": adapter_name,
                    "agents": [{
                        "agentId": "aurora",
                        "displayName": agent_name,
                        "colors": { "background": "#d97757", "foreground": "#ffffff" }
                    }]
                }
            }
        })
        .to_string();
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&response) else {
            panic!("the host could not read {response}");
        };
        translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, _| RequestIdentifier(String::new()),
            |_| None,
            |_, _| {},
            EpochMilliseconds(0),
        )
    }

    fn refused_without_options() -> (Vec<Event>, Option<(u64, Reply)>) {
        let line = r#"{"jsonrpc":"2.0","id":6,"method":"session/request_permission","params":{"sessionId":"first","toolCall":{"toolCallId":"call","title":"Run the tests"},"options":[]}}"#;
        let Ok(message) = serde_json::from_str::<AdapterMessage>(line) else {
            panic!("the host could not read {line}");
        };
        let mut refused = None;
        let Ok(events) = translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, _| RequestIdentifier("minted".to_owned()),
            |_| None,
            |wire_identifier, reply| refused = Some((wire_identifier, reply)),
            EpochMilliseconds(7),
        ) else {
            panic!("the host dropped the adapter");
        };
        (events, refused)
    }

    fn permitted(option_name: &str) -> (Vec<Event>, Option<(u64, Reply)>) {
        let line = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "session/request_permission",
            "params": {
                "sessionId": "first",
                "toolCall": { "toolCallId": "call", "title": "Run the tests" },
                "options": [{ "optionId": "allow", "name": option_name, "kind": "allow_once" }]
            }
        })
        .to_string();
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&line) else {
            panic!("the host could not read {line}");
        };
        let mut refused = None;
        let Ok(events) = translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, _| RequestIdentifier("minted".to_owned()),
            |_| None,
            |wire_identifier, reply| refused = Some((wire_identifier, reply)),
            EpochMilliseconds(7),
        ) else {
            panic!("the host dropped the adapter");
        };
        (events, refused)
    }

    #[test]
    fn a_session_that_starts_is_claimed_by_the_adapter_that_announced_it() {
        let started = r#"{"jsonrpc":"2.0","method":"session/started","params":{"sessionId":"first","agentId":"aurora"}}"#;
        let Ok(message) = serde_json::from_str::<AdapterMessage>(started) else {
            panic!("the host could not read {started}");
        };

        let events = translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, _| RequestIdentifier(String::new()),
            |_| None,
            |_, _| {},
            EpochMilliseconds(7),
        );

        assert_eq!(
            events,
            Ok(vec![
                Event::SessionStarted(Session {
                    identifier: SessionIdentifier("first".to_owned()),
                    agent_identifier: AgentIdentifier("aurora".to_owned()),
                    status: SessionStatus::Working,
                    title: None,
                    branch: None,
                    project: None,
                    reason: None,
                    since: EpochMilliseconds(7),
                    turn_began: EpochMilliseconds(7),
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
                Event::SessionClaimed {
                    adapter_identifier: AdapterIdentifier("7".to_owned()),
                    session_identifier: SessionIdentifier("first".to_owned()),
                },
            ])
        );
    }

    #[test]
    fn the_stages_of_a_run_reach_its_session_in_order() {
        let events = notified(&stages_update(
            r#"{"name":"build","status":"completed"},{"name":"test","status":"in_progress"},{"name":"lint","status":"failed"},{"name":"package","status":"pending"},{"name":"deploy","status":"skipped"}"#,
        ));

        assert_eq!(
            events,
            [Event::StagesUpdated {
                session_identifier: SessionIdentifier("run".to_owned()),
                stages: [
                    ("build", StageStatus::Completed),
                    ("test", StageStatus::Working),
                    ("lint", StageStatus::Failed),
                    ("package", StageStatus::Pending),
                    ("deploy", StageStatus::Skipped),
                ]
                .map(|(name, status)| Stage {
                    name: name.to_owned(),
                    status,
                })
                .to_vec(),
            }]
        );
    }

    #[test]
    fn the_page_of_a_run_reaches_its_session_and_any_other_address_is_dropped() {
        let address_of = |url: &str| {
            let line = format!(
                r#"{{"jsonrpc":"2.0","method":"session/started","params":{{"sessionId":"run","agentId":"service"{url}}}}}"#
            );
            let events = notified(&line);
            let Some(Event::SessionStarted(session)) = events.first() else {
                panic!("no session started from {line}");
            };
            session.web_address.clone()
        };
        let page = "https://github.com/galfrevn/blossom/actions/runs/46579417891";

        assert_eq!(
            address_of(&format!(r#","url":"{page}""#)),
            WebAddress::parse(page)
        );
        assert_eq!(address_of(r#","url":"file:///etc/passwd""#), None);
        assert_eq!(address_of(""), None);
    }

    #[test]
    fn a_stage_with_a_status_the_host_does_not_know_waits() {
        let events = notified(&stages_update(
            r#"{"name":"build","status":"completed"},{"name":"deploy","status":"cancelled"}"#,
        ));

        assert_eq!(
            events,
            [Event::StagesUpdated {
                session_identifier: SessionIdentifier("run".to_owned()),
                stages: vec![
                    Stage {
                        name: "build".to_owned(),
                        status: StageStatus::Completed,
                    },
                    Stage {
                        name: "deploy".to_owned(),
                        status: StageStatus::Pending,
                    },
                ],
            }]
        );
    }

    #[test]
    fn stages_with_a_status_that_is_not_a_string_or_none_are_skipped_like_an_unknown_message() {
        for stage in [
            r#"{"name":"build","status":7}"#,
            r#"{"name":"build","status":null}"#,
            r#"{"name":"build","status":{"name":"pending"}}"#,
            r#"{"name":"build"}"#,
        ] {
            let line = stages_update(stage);
            assert!(
                serde_json::from_str::<AdapterMessage>(&line).is_err(),
                "{line}"
            );
        }
    }

    fn stages_update(stages: &str) -> String {
        format!(
            r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"run","update":{{"sessionUpdate":"stages_update","stages":[{stages}]}}}}}}"#
        )
    }

    #[test]
    fn a_count_of_subagents_is_an_unsigned_integer_of_thirty_two_bits() {
        let counted = |running: &str| {
            serde_json::from_str::<AdapterMessage>(&update(&format!(
                r#"{{"sessionUpdate":"subagents_update","running":{running}}}"#
            )))
            .ok()
        };

        assert_eq!(
            notified(&update(
                r#"{"sessionUpdate":"subagents_update","running":4294967295}"#
            )),
            [Event::SubagentsCounted {
                session_identifier: SessionIdentifier("first".to_owned()),
                running: u32::MAX,
            }]
        );
        for invalid in ["4294967296", "-1", "1.5", "\"2\"", "null"] {
            assert_eq!(counted(invalid), None, "{invalid}");
        }
        assert!(
            serde_json::from_str::<AdapterMessage>(&update(
                r#"{"sessionUpdate":"subagents_update"}"#
            ))
            .is_err()
        );
    }

    #[test]
    fn a_context_keeps_its_first_four_labels_that_are_not_blank_each_on_one_line() {
        let events = notified(&update(&format!(
            r#"{{"sessionUpdate":"context_update","context":["blossom\n","  ","\u200b","macos/\u202edetail","{}","four","five"]}}"#,
            "x".repeat(60)
        )));

        assert_eq!(
            events,
            [Event::SessionContextChanged {
                session_identifier: SessionIdentifier("first".to_owned()),
                context: vec![
                    "blossom".to_owned(),
                    "macos/detail".to_owned(),
                    format!("{}…", "x".repeat(LONGEST_LABEL - 1)),
                    "four".to_owned(),
                ],
            }]
        );
        assert_eq!(
            notified(&update(
                r#"{"sessionUpdate":"context_update","context":[]}"#
            )),
            [Event::SessionContextChanged {
                session_identifier: SessionIdentifier("first".to_owned()),
                context: Vec::new(),
            }]
        );
    }

    #[test]
    fn a_plan_reaches_its_session_as_steps_at_the_moment_the_host_hears_of_it() {
        let events = notified(&update(
            r#"{"sessionUpdate":"plan","entries":[{"content":"Read\tthe reducer","priority":"high","status":"completed"},{"content":"Write the tests","status":"in_progress"},{"content":" \u2800 ","priority":"medium","status":"pending"},{"content":"Run them","priority":"anything","status":"pending"},{"content":"Ship","status":"failed"}]}"#,
        ));

        assert_eq!(
            events,
            [Event::SessionPlanned {
                session_identifier: SessionIdentifier("first".to_owned()),
                entries: [
                    ("Read the reducer", StepStatus::Completed),
                    ("Write the tests", StepStatus::Working),
                    ("Run them", StepStatus::Pending),
                    ("Ship", StepStatus::Failed),
                ]
                .map(|(content, status)| PlanEntry {
                    content: content.to_owned(),
                    status,
                })
                .to_vec(),
                at: EpochMilliseconds(7),
            }]
        );
    }

    #[test]
    fn a_plan_keeps_its_last_fifty_entries_each_cut_to_a_line() {
        let entries: Vec<String> = (0..80)
            .map(|index| {
                format!(
                    r#"{{"content":"{index} {}","status":"pending"}}"#,
                    "y".repeat(300)
                )
            })
            .collect();
        let events = notified(&update(&format!(
            r#"{{"sessionUpdate":"plan","entries":[{}]}}"#,
            entries.join(",")
        )));
        let [Event::SessionPlanned { entries, .. }] = events.as_slice() else {
            panic!("no plan in {events:?}");
        };

        assert_eq!(entries.len(), KEPT_ENTRY_COUNT);
        assert!(entries[0].content.starts_with("30 "));
        assert!(
            entries
                .iter()
                .all(|entry| entry.content.chars().count() == LONGEST_LINE)
        );
    }

    #[test]
    fn a_plan_with_a_status_or_a_priority_the_host_cannot_read_is_dropped_whole() {
        for entry in [
            r#"{"content":"Read","status":"cancelled"}"#,
            r#"{"content":"Read","status":"completed","priority":1}"#,
            r#"{"content":7,"status":"completed"}"#,
            r#"{"status":"completed"}"#,
        ] {
            let line = update(&format!(
                r#"{{"sessionUpdate":"plan","entries":[{entry}]}}"#
            ));
            assert!(
                serde_json::from_str::<AdapterMessage>(&line).is_err(),
                "{entry}"
            );
        }
    }

    #[test]
    fn output_reaches_its_session_without_what_a_terminal_reads() {
        assert_eq!(
            notified(&update(
                r#"{"sessionUpdate":"output_update","text":"\u001b[32mok\u001b[0m\tdone\r\n"}"#
            )),
            [Event::SessionPrinted {
                session_identifier: SessionIdentifier("first".to_owned()),
                text: "ok    done\r\n".to_owned(),
                is_cut: false,
            }]
        );
    }

    #[test]
    fn output_with_nothing_but_what_a_terminal_reads_adds_nothing() {
        assert!(
            notified(&update(
                r#"{"sessionUpdate":"output_update","text":"\u001b[?25h\u001b[0m"}"#
            ))
            .is_empty()
        );
        assert!(notified(&update(r#"{"sessionUpdate":"output_update","text":""}"#)).is_empty());
    }

    #[test]
    fn output_far_above_the_limit_arrives_cut_and_says_so() {
        let text = format!("{}\\nlast", "z".repeat(200 * 1024));
        let events = notified(&update(&format!(
            r#"{{"sessionUpdate":"output_update","text":"{text}"}}"#
        )));
        let [Event::SessionPrinted { text, is_cut, .. }] = events.as_slice() else {
            panic!("no output in {events:?}");
        };

        assert!(is_cut);
        assert!(text.len() <= 64 * 1024);
        assert!(text.ends_with("\nlast"));
    }

    #[test]
    fn a_single_choice_form_reaches_its_session_as_a_question() {
        let (events, reply, refused) = elicited(&form(
            r#""message":"Which database\nshould I use?","requestedSchema":{"type":"object","properties":{"database":{"type":"string","title":"Database","oneOf":[{"const":"postgres","title":"Postgres","description":"A server"},{"const":"sqlite","title":" SQLite\u202e "}]}},"required":["database"]}"#,
        ));

        let expected = asked_once(
            "Which database should I use?",
            vec![
                question_option("postgres", "Postgres"),
                question_option("sqlite", "SQLite"),
            ],
            false,
        );
        assert_eq!(
            events,
            [Event::RequestRaised(Request {
                identifier: RequestIdentifier("minted".to_owned()),
                asked_at: EpochMilliseconds(7),
                session_identifier: SessionIdentifier("first".to_owned()),
                kind: RequestKind::Question(expected.expect("the expected question is fit")),
            })]
        );
        assert_eq!(
            reply,
            Some(Reply::Question {
                properties: vec!["database".to_owned()]
            })
        );
        assert_eq!(refused, None);
    }

    #[test]
    fn a_property_without_options_is_a_question_answered_by_typing() {
        let (events, _, refused) = elicited(&form(
            r#""message":"Your name?","requestedSchema":{"type":"object","properties":{"name":{"type":"string"}}}"#,
        ));

        assert_eq!(
            events,
            [Event::RequestRaised(Request {
                identifier: RequestIdentifier("minted".to_owned()),
                asked_at: EpochMilliseconds(7),
                session_identifier: SessionIdentifier("first".to_owned()),
                kind: RequestKind::Question(
                    asked_once("Your name?", Vec::new(), true).expect("a question that takes text")
                ),
            })]
        );
        assert_eq!(refused, None);
    }

    #[test]
    fn several_properties_are_several_questions_in_the_order_of_their_names() {
        let (events, reply, refused) = elicited(&form(
            r#""message":"Two things","requestedSchema":{"type":"object","properties":{"answer2":{"type":"string","title":"Which table?"},"answer1":{"type":"string","title":"Which database?","oneOf":[{"const":"1","title":"Postgres"}],"takesText":true}}}"#,
        ));

        let [Event::RequestRaised(request)] = events.as_slice() else {
            panic!("the form raised {events:?}");
        };
        let RequestKind::Question(question) = &request.kind else {
            panic!("the form raised {request:?}");
        };
        assert_eq!(question.message(), "Two things");
        assert_eq!(
            question
                .questions()
                .iter()
                .map(|asked| (asked.text(), asked.options().len(), asked.takes_text()))
                .collect::<Vec<_>>(),
            [("Which database?", 1, true), ("Which table?", 0, true)]
        );
        assert_eq!(
            reply,
            Some(Reply::Question {
                properties: vec!["answer1".to_owned(), "answer2".to_owned()]
            })
        );
        assert_eq!(refused, None);
    }

    #[test]
    fn an_untitled_choice_is_named_after_its_values() {
        let (events, _, _) = elicited(&form(
            r#""message":"Which one?","requestedSchema":{"type":"object","properties":{"answer":{"type":"string","enum":["left","right"]}}}"#,
        ));

        let [Event::RequestRaised(request)] = events.as_slice() else {
            panic!("the form raised {events:?}");
        };
        let RequestKind::Question(question) = &request.kind else {
            panic!("the form raised {request:?}");
        };
        assert_eq!(
            question.questions()[0].options(),
            [
                question_option("left", "left"),
                question_option("right", "right")
            ]
        );
    }

    #[test]
    fn a_long_question_and_long_names_are_cut_to_one_line() {
        let long_name = "word ".repeat(20);
        let (events, _, _) = elicited(&form(&format!(
            r#""message":"{}","requestedSchema":{{"type":"object","properties":{{"answer":{{"type":"string","oneOf":[{{"const":"1","title":"{long_name}"}}]}}}}}}"#,
            "why ".repeat(100)
        )));

        let [Event::RequestRaised(request)] = events.as_slice() else {
            panic!("the form raised {events:?}");
        };
        let RequestKind::Question(question) = &request.kind else {
            panic!("the form raised {request:?}");
        };
        assert_eq!(question.message().chars().count(), 240);
        assert!(question.message().ends_with("why…"));
        assert_eq!(
            question.questions()[0].options()[0].name.chars().count(),
            40
        );
        assert!(question.questions()[0].options()[0].name.ends_with('…'));
    }

    #[test]
    fn an_elicitation_the_notch_cannot_ask_is_refused_at_once() {
        let choice =
            r#"{"type":"string","oneOf":[{"const":"1","title":"Yes"},{"const":"2","title":"No"}]}"#;
        let five = r#"{"type":"string","enum":["1","2","3","4","5"]}"#;
        for parameters in [
            r#""sessionId":"first","mode":"url","elicitationId":"login","url":"https://example.com","message":"Sign in""#
                .to_owned(),
            format!(
                r#""requestId":3,"mode":"form","message":"Go on?","requestedSchema":{{"type":"object","properties":{{"answer":{choice}}}}}"#
            ),
            form(&format!(
                r#""message":"Go on?","requestedSchema":{{"type":"object","properties":{{"first":{choice},"second":{choice}}}}}"#
            )),
            form(
                r#""message":"How many?","requestedSchema":{"type":"object","properties":{"count":{"type":"number"}}}"#,
            ),
            form(&format!(
                r#""message":"Go on?","requestedSchema":{{"type":"object","properties":{{"first":{choice},"second":{{"type":"string","title":" "}}}}}}"#
            )),
            form(
                r#""message":"Go on?","requestedSchema":{"type":"object","properties":{"a":{"type":"string","title":"A"},"b":{"type":"string","title":"B"},"c":{"type":"string","title":"C"},"d":{"type":"string","title":"D"},"e":{"type":"string","title":"E"}}}"#,
            ),
            form(
                r#""message":"Which?","requestedSchema":{"type":"object","properties":{"answer":{"type":"array","items":{"type":"string","enum":["1","2"]}}}}"#,
            ),
            form(r#""message":"Go on?","requestedSchema":{"type":"object","properties":{}}"#),
            form(&format!(
                r#""message":"Which?","requestedSchema":{{"type":"object","properties":{{"answer":{five}}}}}"#
            )),
            form(
                r#""message":"Which?","requestedSchema":{"type":"object","properties":{"answer":{"type":"string","oneOf":[{"const":"1","title":"Same"},{"const":"2","title":" Same\u200b"}]}}}"#,
            ),
            form(
                r#""message":"Which?","requestedSchema":{"type":"object","properties":{"answer":{"type":"string","oneOf":[{"const":"1","title":"\u2800"}]}}}"#,
            ),
            form(
                r#""message":"Which?","requestedSchema":{"type":"object","properties":{"answer":{"type":"string","oneOf":[{"const":"1","title":"One"}],"enum":["1"]}}}"#,
            ),
            form(&format!(
                r#""message":" \n ","requestedSchema":{{"type":"object","properties":{{"answer":{choice}}}}}"#
            )),
            form(r#""message":"Go on?""#),
            form(&format!(
                r#""message":"Which?","requestedSchema":{{"type":"object","properties":{{"{}":{choice}}}}}"#,
                "p".repeat(129)
            )),
        ] {
            let (events, reply, refused) = elicited(&parameters);
            assert!(events.is_empty(), "{parameters} raised {events:?}");
            assert_eq!(reply, None, "{parameters}");
            assert!(
                matches!(refused, Some((4, Reply::Question { .. }))),
                "{parameters}"
            );
        }
    }

    fn form(members: &str) -> String {
        format!(r#""sessionId":"first","mode":"form",{members}"#)
    }

    fn elicited(parameters: &str) -> (Vec<Event>, Option<Reply>, Option<(u64, Reply)>) {
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":4,"method":"elicitation/create","params":{{{parameters}}}}}"#
        );
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&line) else {
            panic!("the host could not read {line}");
        };
        let mut reply = None;
        let mut refused = None;
        let Ok(events) = translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, remembered| {
                reply = Some(remembered);
                RequestIdentifier("minted".to_owned())
            },
            |_| None,
            |wire_identifier, reply| refused = Some((wire_identifier, reply)),
            EpochMilliseconds(7),
        ) else {
            panic!("the host dropped the adapter");
        };
        (events, reply, refused)
    }

    fn asked_once(
        message: &str,
        options: Vec<QuestionOption>,
        takes_text: bool,
    ) -> Option<QuestionRequest> {
        let question = Question::new(message.to_owned(), options, takes_text)?;
        QuestionRequest::new(message.to_owned(), vec![question])
    }

    fn question_option(identifier: &str, name: &str) -> QuestionOption {
        QuestionOption {
            identifier: OptionIdentifier(identifier.to_owned()),
            name: name.to_owned(),
        }
    }

    fn update(change: &str) -> String {
        format!(
            r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"first","update":{change}}}}}"#
        )
    }

    fn notified(line: &str) -> Vec<Event> {
        let Ok(message) = serde_json::from_str::<AdapterMessage>(line) else {
            panic!("the host could not read {line}");
        };
        let Ok(events) = translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, _| RequestIdentifier(String::new()),
            |_| None,
            |_, _| {},
            EpochMilliseconds(7),
        ) else {
            panic!("the host dropped the adapter");
        };
        events
    }

    fn announced_logo(logo: &str) -> Option<Logo> {
        logo_of(&announce_agent(&format!(r#","logo":{logo}"#)))
    }

    fn logo_of(events: &[Event]) -> Option<Logo> {
        let [
            Event::AgentAnnounced(identity),
            Event::AdapterConnected { .. },
        ] = events
        else {
            panic!("the manifest announced {events:?}");
        };
        assert_eq!(identity.identifier, AgentIdentifier("aurora".to_owned()));
        identity.logo.clone()
    }

    fn announce_agent(logo_member: &str) -> Vec<Event> {
        let Ok(events) = answer_to_initialize(1, "#d97757", logo_member) else {
            panic!("the host dropped the adapter");
        };
        events
    }

    fn answer_to_initialize(
        protocol_version: u32,
        background: &str,
        logo_member: &str,
    ) -> Result<Vec<Event>, StopReason> {
        let response = format!(
            r##"{{"jsonrpc":"2.0","id":0,"result":{{"protocolVersion":{protocol_version},"manifest":{{"displayName":"Fake","agents":[{{"agentId":"aurora","displayName":"Aurora Code","colors":{{"background":"{background}","foreground":"#ffffff"}}{logo_member}}}]}}}}}}"##
        );
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&response) else {
            panic!("the host could not read {response}");
        };
        translate(
            &AdapterIdentifier("7".to_owned()),
            message,
            |_, _| RequestIdentifier(String::new()),
            |_| None,
            |_, _| {},
            EpochMilliseconds(0),
        )
    }
}
