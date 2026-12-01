use blossom_application::event::Event;
use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color, InvalidColor};
use blossom_domain::logo::Logo;
use blossom_domain::request::{
    PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest, Request,
    RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::initialize::{AgentManifest, InitializeResult};
use blossom_protocol::logo;
use blossom_protocol::message::{AdapterMessage, AdapterNotification, AdapterRequest};
use blossom_protocol::permission;
use blossom_protocol::session::{self, SessionChange};

pub(super) struct Incompatible;

pub(super) fn translate(
    message: AdapterMessage,
    remember: impl FnOnce(u64) -> RequestIdentifier,
    find: impl FnOnce(u64) -> Option<RequestIdentifier>,
) -> Result<Vec<Event>, Incompatible> {
    match message {
        AdapterMessage::Response(response) => announce(response.result),
        AdapterMessage::Notification(notification) => Ok(match notification.call {
            AdapterNotification::SessionStarted(started) => vec![Event::SessionStarted(Session {
                identifier: SessionIdentifier(started.session_identifier),
                agent_identifier: AgentIdentifier(started.agent_identifier),
                status: SessionStatus::Working,
            })],
            AdapterNotification::SessionUpdate(update) => {
                let SessionChange::StatusUpdate { status } = update.update;
                vec![Event::SessionUpdated {
                    session_identifier: SessionIdentifier(update.session_identifier),
                    status: session_status(status),
                }]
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
                    description: permission.tool_call.title,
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

fn drawable(logo: logo::Logo) -> Option<Logo> {
    match logo {
        logo::Logo::Catalog(name) => Logo::from_catalog(&name),
        logo::Logo::Path(data) => Logo::from_path(&data),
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
        let Ok(events) = translate(message, |_| RequestIdentifier(String::new()), |_| None) else {
            panic!("the host dropped the adapter");
        };
        events
    }
}
