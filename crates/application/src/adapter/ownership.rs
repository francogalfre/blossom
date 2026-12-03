use super::AdapterIdentifier;
use crate::acting::ActionAnswer;
use crate::event::Event;

pub(crate) fn owned_by(adapter_identifier: &AdapterIdentifier, mut event: Event) -> Option<Event> {
    let own = |identifier: &mut String| {
        *identifier = format!("{}/{identifier}", adapter_identifier.0);
    };
    match &mut event {
        Event::AgentAnnounced(identity) => own(&mut identity.identifier.0),
        Event::SessionStarted(session) => {
            own(&mut session.identifier.0);
            own(&mut session.agent_identifier.0);
        }
        Event::SessionUpdated {
            session_identifier, ..
        }
        | Event::SessionActed {
            session_identifier, ..
        }
        | Event::SessionTitled {
            session_identifier, ..
        }
        | Event::SessionBranched {
            session_identifier, ..
        }
        | Event::SessionProjectNamed {
            session_identifier, ..
        }
        | Event::SessionPlaced {
            session_identifier, ..
        }
        | Event::StagesUpdated {
            session_identifier, ..
        }
        | Event::SubagentsCounted {
            session_identifier, ..
        }
        | Event::SessionContextChanged {
            session_identifier, ..
        }
        | Event::SessionPlanned {
            session_identifier, ..
        }
        | Event::SessionPrinted {
            session_identifier, ..
        }
        | Event::ChangesRead {
            session_identifier, ..
        }
        | Event::SessionClosed(session_identifier) => own(&mut session_identifier.0),
        Event::LimitsOffered {
            agent_identifier, ..
        }
        | Event::ChangesOffered { agent_identifier }
        | Event::LimitsRead {
            agent_identifier, ..
        } => own(&mut agent_identifier.0),
        Event::RequestRaised(request) => own(&mut request.session_identifier.0),
        Event::RequestWithdrawn(_) => {}
        Event::CapabilitiesDeclared {
            agent_identifier, ..
        } => own(&mut agent_identifier.0),
        Event::ActionAnswered { answer, .. } => {
            if let ActionAnswer::Started(session_identifier) = answer {
                own(&mut session_identifier.0);
            }
        }
        Event::AdapterConnected {
            adapter_identifier: reporting,
            agent_identifiers,
            ..
        } if reporting == adapter_identifier => {
            for agent_identifier in agent_identifiers {
                own(&mut agent_identifier.0);
            }
        }
        Event::SessionClaimed {
            adapter_identifier: reporting,
            session_identifier,
        } if reporting == adapter_identifier => own(&mut session_identifier.0),
        Event::AdapterStopped {
            adapter_identifier: reporting,
            ..
        } if reporting == adapter_identifier => {}
        Event::AdapterConnected { .. }
        | Event::SessionClaimed { .. }
        | Event::AdapterStopped { .. }
        | Event::ConfigurationSaveEnded { .. }
        | Event::PluginReported(_)
        | Event::CatalogReported(_)
        | Event::ConnectionReported(_)
        | Event::PackageReported(_)
        | Event::WorktreeReported(_)
        | Event::IntentReceived(_)
        | Event::SignalReceived(_) => return None,
    }
    Some(event)
}
