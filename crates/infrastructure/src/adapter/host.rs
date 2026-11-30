use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use blossom_application::configuration::AdapterCommand;
use blossom_application::ports::{AdapterError, AdapterHost, EventSink};
use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::envelope::{JsonRpcVersion, Request, Response};
use blossom_protocol::initialize::InitializeParameters;
use blossom_protocol::message::{AdapterMessage, HostRequest};
use blossom_protocol::permission::{PermissionOutcome, PermissionResult};

use super::connection::Connection;
use super::origins::Origins;
use super::translation::translate;

const INITIALIZE_REQUEST_IDENTIFIER: u64 = 0;

#[derive(Default)]
pub struct StdioAdapterHost {
    origins: Arc<Mutex<Origins>>,
}

impl AdapterHost for StdioAdapterHost {
    fn launch(&self, command: &AdapterCommand, sink: EventSink) -> Result<(), AdapterError> {
        let failure = |reason: io::Error| AdapterError {
            program: command.program.clone(),
            reason: reason.to_string(),
        };

        let mut process = Command::new(&command.program)
            .args(&command.arguments)
            .current_dir(&command.working_directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(failure)?;
        let connection = Arc::new(Connection::new(
            process.stdin.take().expect("stdin is piped"),
        ));
        let output = process.stdout.take().expect("stdout is piped");

        send_initialize(&connection).map_err(failure)?;

        let origins = Arc::clone(&self.origins);
        thread::spawn(move || {
            forward_events(BufReader::new(output), &connection, &origins, &sink);
            lock(&origins).forget(&connection);
            drop(connection);
            let _ = process.kill();
            let _ = process.wait();
        });
        Ok(())
    }

    fn answer(
        &self,
        request_identifier: &RequestIdentifier,
        option_identifier: &PermissionOptionIdentifier,
    ) {
        let Some(origin) = lock(&self.origins).take(request_identifier) else {
            return;
        };
        let _ = origin.connection.send(&Response {
            jsonrpc: JsonRpcVersion::Two,
            id: origin.wire_identifier,
            result: PermissionResult {
                outcome: PermissionOutcome::Selected {
                    option_identifier: option_identifier.0.clone(),
                },
            },
        });
    }
}

fn send_initialize(connection: &Connection) -> io::Result<()> {
    connection.send(&Request {
        jsonrpc: JsonRpcVersion::Two,
        id: INITIALIZE_REQUEST_IDENTIFIER,
        call: HostRequest::Initialize(InitializeParameters {
            protocol_version: PROTOCOL_VERSION,
        }),
    })
}

fn forward_events(
    output: impl BufRead,
    connection: &Arc<Connection>,
    origins: &Mutex<Origins>,
    sink: &EventSink,
) {
    for line in output.lines() {
        let Ok(line) = line else { return };
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&line) else {
            continue;
        };
        let remember = |wire_identifier| lock(origins).remember(connection, wire_identifier);
        let Ok(events) = translate(message, remember) else {
            return;
        };
        events.into_iter().for_each(|event| sink(event));
    }
}

fn lock(origins: &Mutex<Origins>) -> MutexGuard<'_, Origins> {
    origins.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver};
    use std::time::Duration;

    use blossom_application::event::Event;
    use blossom_domain::session::{SessionIdentifier, SessionStatus};

    use super::*;

    const PATIENCE: Duration = Duration::from_secs(10);

    const FAKE_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"manifest":{"displayName":"Fake","agents":[]}}}'
printf '%s\n' '{"jsonrpc":"2.0","id":7,"method":"session/request_permission","params":{"sessionId":"first","toolCall":{"toolCallId":"call","title":"Run the tests"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
printf '%s\n' '{"jsonrpc":"2.0","id":8,"method":"session/request_permission","params":{"sessionId":"second","toolCall":{"toolCallId":"call","title":"Run the tests"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
read -r answer
case "$answer" in
  *'"id":7'*'"optionId":"allow"'*) status=completed ;;
  *) status=failed ;;
esac
printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"%s"}}}\n' "$status"
"#;

    #[test]
    fn an_answer_reaches_the_request_it_resolves() {
        let host = StdioAdapterHost::default();
        let (sender, events) = mpsc::channel();
        let command = AdapterCommand {
            program: "sh".to_owned(),
            arguments: vec!["-c".to_owned(), FAKE_ADAPTER.to_owned()],
            working_directory: PathBuf::from("."),
        };
        host.launch(
            &command,
            Arc::new(move |event| {
                let _ = sender.send(event);
            }),
        )
        .unwrap();

        let first = raised_request(&events);
        let second = raised_request(&events);
        assert_ne!(first, second);

        host.answer(&first, &PermissionOptionIdentifier("allow".to_owned()));

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Completed,
            })
        );
    }

    fn raised_request(events: &Receiver<Event>) -> RequestIdentifier {
        let Ok(Event::RequestRaised(request)) = events.recv_timeout(PATIENCE) else {
            panic!("the fake adapter raised no request");
        };
        request.identifier
    }
}
