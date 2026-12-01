use blossom_application::event::Event;
use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color, InvalidColor};
use blossom_domain::request::{
    PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest, Request,
    RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Activity, Progress, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::initialize::{AgentManifest, InitializeResult};
use blossom_protocol::message::{AdapterMessage, AdapterNotification, AdapterRequest};
use blossom_protocol::permission;
use blossom_protocol::session::{self, SessionChange};

use super::line::{one_line, with_what_hides_shown};
use crate::logo::drawable;

pub(super) struct Incompatible;

pub(super) fn translate(
    message: AdapterMessage,
    remember: impl FnOnce(u64) -> RequestIdentifier,
    find: impl FnOnce(u64) -> Option<RequestIdentifier>,
    now: EpochMilliseconds,
) -> Result<Vec<Event>, Incompatible> {
    match message {
        AdapterMessage::Response(response) => announce(response.result),
        AdapterMessage::Notification(notification) => Ok(match notification.call {
            AdapterNotification::SessionStarted(started) => vec![Event::SessionStarted(Session {
                identifier: SessionIdentifier(started.session_identifier),
                agent_identifier: AgentIdentifier(started.agent_identifier),
                status: SessionStatus::Working,
                title: None,
                reason: None,
                since: now,
                activity: None,
            })],
            AdapterNotification::SessionUpdate(update) => {
                let session_identifier = SessionIdentifier(update.session_identifier);
                match update.update {
                    SessionChange::StatusUpdate { status, reason } => {
                        vec![Event::SessionUpdated {
                            session_identifier,
                            status: session_status(status),
                            reason: reason.as_deref().and_then(one_line),
                            at: now,
                        }]
                    }
                    SessionChange::ActivityUpdate { activity, progress } => {
                        vec![Event::SessionActed {
                            session_identifier,
                            activity: one_line(&activity).map(|description| Activity {
                                description,
                                progress: progress.and_then(|progress| {
                                    Progress::new(progress.completed, progress.total)
                                }),
                            }),
                        }]
                    }
                    SessionChange::SessionInfoUpdate { title } => title
                        .as_deref()
                        .and_then(one_line)
                        .map(|title| Event::SessionTitled {
                            session_identifier,
                            title,
                        })
                        .into_iter()
                        .collect(),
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
        AdapterMessage::Request(request) => {
            let AdapterRequest::RequestPermission(permission) = request.call;
            Ok(vec![Event::RequestRaised(Request {
                identifier: remember(request.id),
                session_identifier: SessionIdentifier(permission.session_identifier),
                kind: RequestKind::Permission(PermissionRequest {
                    description: with_what_hides_shown(&permission.tool_call.title),
                    options: permission
                        .options
                        .into_iter()
                        .map(permission_option)
                        .collect(),
                }),
            })])
        }
    }
}

fn announce(result: InitializeResult) -> Result<Vec<Event>, Incompatible> {
    if result.protocol_version != PROTOCOL_VERSION {
        return Err(Incompatible);
    }
    result
        .manifest
        .agents
        .into_iter()
        .map(|agent| agent_identity(agent).map(Event::AgentAnnounced))
        .collect::<Result<_, _>>()
        .map_err(|_| Incompatible)
}

fn agent_identity(agent: AgentManifest) -> Result<AgentIdentity, InvalidColor> {
    Ok(AgentIdentity {
        identifier: AgentIdentifier(agent.agent_identifier),
        display_name: agent.display_name,
        appearance: AgentAppearance {
            background: Color::from_hexadecimal(&agent.colors.background)?,
            foreground: Color::from_hexadecimal(&agent.colors.foreground)?,
        },
        logo: agent.logo.and_then(drawable),
    })
}

fn session_status(status: session::SessionStatus) -> SessionStatus {
    match status {
        session::SessionStatus::Working => SessionStatus::Working,
        session::SessionStatus::RequiresAction => SessionStatus::Waiting,
        session::SessionStatus::Completed => SessionStatus::Completed,
        session::SessionStatus::Failed => SessionStatus::Failed,
    }
}

fn permission_option(option: permission::PermissionOption) -> PermissionOption {
    PermissionOption {
        identifier: PermissionOptionIdentifier(option.option_identifier),
        name: option.name,
        kind: match option.kind {
            permission::PermissionOptionKind::AllowOnce => PermissionOptionKind::AllowOnce,
            permission::PermissionOptionKind::AllowAlways => PermissionOptionKind::AllowAlways,
            permission::PermissionOptionKind::RejectOnce => PermissionOptionKind::RejectOnce,
            permission::PermissionOptionKind::RejectAlways => PermissionOptionKind::RejectAlways,
        },
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::logo::Logo;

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
            events,
            [Event::SessionStarted(Session {
                identifier: SessionIdentifier("first".to_owned()),
                agent_identifier: AgentIdentifier("aurora".to_owned()),
                status: SessionStatus::Working,
                title: None,
                reason: None,
                since: EpochMilliseconds(7),
                activity: None,
            })]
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
        let notification = format!(r#"{{"jsonrpc":"2.0",{call}}}"#);
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&notification) else {
            panic!("the host could not read {notification}");
        };
        let Ok(events) = translate(
            message,
            |_| RequestIdentifier(String::new()),
            |_| None,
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
        let [Event::AgentAnnounced(identity)] = events else {
            panic!("the manifest announced {events:?}");
        };
        assert_eq!(identity.identifier, AgentIdentifier("aurora".to_owned()));
        identity.logo.clone()
    }

    fn announce_agent(logo_member: &str) -> Vec<Event> {
        let response = format!(
            r##"{{"jsonrpc":"2.0","id":0,"result":{{"protocolVersion":1,"manifest":{{"displayName":"Fake","agents":[{{"agentId":"aurora","displayName":"Aurora Code","colors":{{"background":"#d97757","foreground":"#ffffff"}}{logo_member}}}]}}}}}}"##
        );
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&response) else {
            panic!("the host could not read {response}");
        };
        let Ok(events) = translate(
            message,
            |_| RequestIdentifier(String::new()),
            |_| None,
            EpochMilliseconds(0),
        ) else {
            panic!("the host dropped the adapter");
        };
        events
    }
}
