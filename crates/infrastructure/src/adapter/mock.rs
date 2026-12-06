use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use blossom_application::acting::{
    ActionAnswer, ActionIdentifier, Approval, Capabilities, Folder, Prompt, Refusal, SessionCall,
};
use blossom_application::adapter::{AdapterIdentifier, LaunchNumber};
use blossom_application::configuration::{AdapterCommand, AdapterSource};
use blossom_application::event::Event;
use blossom_application::outcome::Outcome;
use blossom_application::package::PackageTrust;
use blossom_application::ports::AdapterHost;
use blossom_domain::agent::AgentIdentifier;
use blossom_domain::request::OptionIdentifier;
use blossom_domain::session::{SessionIdentifier, SessionStatus, StepStatus};

use super::StdioAdapterHost;
use crate::package::PackageFolders;
use crate::temporary::TemporaryFolder;

const PATIENCE: Duration = Duration::from_secs(20);
const LAUNCH: LaunchNumber = LaunchNumber(1);
const OWNED: &str = "claude-owned-1";
const OBSERVED: &str = "claude-session";
const LONGEST_SCRIPTED_TURN: Duration = Duration::from_millis(4_500);

#[test]
fn the_mock_adapter_starts_continues_cancels_and_closes_a_session_blossom_owns() {
    let project = TemporaryFolder::new("mock");
    let host = StdioAdapterHost::new(
        PathBuf::from("."),
        Arc::new(PackageFolders::new(nowhere(), nowhere())),
    );
    let events = launch(&host);
    let declared = until(&events, |event| {
        matches!(event, Event::CapabilitiesDeclared { .. })
    });
    assert_eq!(
        declared,
        Event::CapabilitiesDeclared {
            agent_identifier: AgentIdentifier("claude".to_owned()),
            capabilities: Capabilities {
                can_start: true,
                can_prompt: true,
                can_cancel: true,
            },
        }
    );

    host.act(
        LAUNCH,
        SessionCall::Start {
            action_identifier: ActionIdentifier(1),
            agent_identifier: "claude".to_owned(),
            folder: Folder::chosen(project.0.to_str().unwrap()).unwrap(),
            approval: Approval::AskBeforeCommands,
        },
    );
    until(
        &events,
        |event| matches!(event, Event::SessionStarted(session) if session.identifier == owned()),
    );
    assert_eq!(
        until(&events, is_answer),
        answered(1, ActionAnswer::Started(owned()))
    );

    host.act(LAUNCH, prompt(2, "Write the tests"));
    let Event::RequestRaised(request) = until(
        &events,
        |event| matches!(event, Event::RequestRaised(request) if request.session_identifier == owned()),
    ) else {
        unreachable!();
    };
    host.answer(
        &request.identifier,
        &Outcome::Selected(OptionIdentifier("allow".to_owned())),
    );
    until(&events, |event| is_status(event, SessionStatus::Completed));
    assert_eq!(until(&events, is_answer), answered(2, ActionAnswer::Ended));

    host.act(LAUNCH, prompt(3, "Then commit"));
    let continued = gathered(&events, is_answer);
    assert_eq!(continued.last(), Some(&answered(3, ActionAnswer::Ended)));
    assert!(
        !continued
            .iter()
            .any(|event| matches!(event, Event::RequestRaised(_)))
    );

    host.act(LAUNCH, prompt(4, "Keep going"));
    until(&events, |event| is_status(event, SessionStatus::Working));
    host.act(
        LAUNCH,
        SessionCall::Cancel {
            session_identifier: OWNED.to_owned(),
        },
    );
    let cancelled = gathered(&events, is_answer);
    assert_eq!(cancelled.last(), Some(&answered(4, ActionAnswer::Ended)));
    assert!(!cancelled.iter().any(is_finished_plan));

    host.act(
        LAUNCH,
        SessionCall::Close {
            action_identifier: ActionIdentifier(5),
            session_identifier: OWNED.to_owned(),
        },
    );
    let closed = gathered(&events, is_answer);
    assert!(closed.contains(&Event::SessionClosed(owned())));
    assert_eq!(closed.last(), Some(&answered(5, ActionAnswer::Closed)));

    host.act(LAUNCH, prompt(6, "Anyone there?"));
    assert_eq!(
        until(&events, is_answer),
        answered(6, ActionAnswer::Refused(Refusal::Unknown))
    );
    host.shut_down();
}

#[test]
fn the_mock_adapter_stops_a_turn_it_plays_by_itself_with_no_prompt_of_blossom_in_flight() {
    let host = StdioAdapterHost::new(
        PathBuf::from("."),
        Arc::new(PackageFolders::new(nowhere(), nowhere())),
    );
    let events = launch(&host);
    until(
        &events,
        |event| matches!(event, Event::SessionStarted(session) if session.identifier == observed()),
    );

    host.act(
        LAUNCH,
        SessionCall::Cancel {
            session_identifier: OBSERVED.to_owned(),
        },
    );
    let stopped = gathered(&events, |event| {
        matches!(
            event,
            Event::SessionUpdated { session_identifier, status: SessionStatus::Completed, .. }
                if *session_identifier == observed()
        )
    });
    assert!(!stopped.iter().any(|event| matches!(
        event,
        Event::SessionPlanned { session_identifier, entries, .. }
            if *session_identifier == observed()
                && entries.iter().any(|entry| entry.status == StepStatus::Failed)
    )));

    let afterwards = received_for(&events, LONGEST_SCRIPTED_TURN);
    assert!(!afterwards.iter().any(|event| matches!(
        event,
        Event::SessionPlanned { session_identifier, .. }
            | Event::SessionPrinted { session_identifier, .. }
            if *session_identifier == observed()
    )));
    host.shut_down();
}

fn launch(host: &StdioAdapterHost) -> Receiver<Event> {
    let mock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../adapters/mock/source/main.ts");
    let (sender, events) = mpsc::channel();
    host.launch(
        LAUNCH,
        &AdapterIdentifier("1".to_owned()),
        &AdapterSource::Command(AdapterCommand {
            program: "bun".to_owned(),
            arguments: vec![
                "run".to_owned(),
                mock.to_string_lossy().into_owned(),
                "1".to_owned(),
            ],
        }),
        &PackageTrust::default(),
        Arc::new(move |reported| {
            for event in reported {
                let _ = sender.send(event);
            }
        }),
    )
    .unwrap();
    events
}

fn gathered(events: &Receiver<Event>, last: impl Fn(&Event) -> bool) -> Vec<Event> {
    let mut gathered = Vec::new();
    loop {
        let Ok(event) = events.recv_timeout(PATIENCE) else {
            panic!("the mock adapter went quiet after {gathered:?}");
        };
        let is_last = last(&event);
        gathered.push(event);
        if is_last {
            return gathered;
        }
    }
}

fn received_for(events: &Receiver<Event>, span: Duration) -> Vec<Event> {
    let deadline = Instant::now() + span;
    let mut received = Vec::new();
    while let Ok(event) = events.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        received.push(event);
    }
    received
}

fn until(events: &Receiver<Event>, wanted: impl Fn(&Event) -> bool) -> Event {
    gathered(events, wanted).pop().unwrap()
}

fn is_answer(event: &Event) -> bool {
    matches!(event, Event::ActionAnswered { .. })
}

fn is_status(event: &Event, wanted: SessionStatus) -> bool {
    matches!(
        event,
        Event::SessionUpdated { session_identifier, status, .. }
            if *session_identifier == owned() && *status == wanted
    )
}

fn is_finished_plan(event: &Event) -> bool {
    matches!(
        event,
        Event::SessionPlanned { session_identifier, entries, .. }
            if *session_identifier == owned()
                && entries.iter().all(|entry| entry.status == StepStatus::Completed)
    )
}

fn prompt(action_identifier: u64, text: &str) -> SessionCall {
    SessionCall::Prompt {
        action_identifier: ActionIdentifier(action_identifier),
        session_identifier: OWNED.to_owned(),
        prompt: Prompt::typed(text).unwrap(),
    }
}

fn answered(action_identifier: u64, answer: ActionAnswer) -> Event {
    Event::ActionAnswered {
        action_identifier: ActionIdentifier(action_identifier),
        answer,
    }
}

fn owned() -> SessionIdentifier {
    SessionIdentifier(OWNED.to_owned())
}

fn observed() -> SessionIdentifier {
    SessionIdentifier(OBSERVED.to_owned())
}

fn nowhere() -> &'static Path {
    Path::new("/nonexistent")
}
