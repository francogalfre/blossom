use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use blossom_application::configuration::AdapterCommand;
use blossom_application::event::Event;
use blossom_application::outcome::Outcome;
use blossom_application::ports::{AdapterError, AdapterHost, EventSink};
use blossom_domain::request::RequestIdentifier;
use blossom_domain::time::EpochMilliseconds;
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::envelope::{JsonRpcVersion, Request, Response};
use blossom_protocol::initialize::InitializeParameters;
use blossom_protocol::message::{AdapterMessage, HostRequest};
use blossom_protocol::permission::{PermissionOutcome, PermissionResult};

use super::connection::Connection;
use super::origins::Origins;
use super::search::SearchPath;
use super::translation::translate;

const INITIALIZE_REQUEST_IDENTIFIER: u64 = 0;

#[derive(Default)]
pub struct StdioAdapterHost {
    origins: Arc<Mutex<Origins>>,
    search_path: SearchPath,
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
            .env("PATH", self.search_path.as_os_str())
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
            let withdrawn = lock(&origins).forget(&connection);
            withdrawn
                .into_iter()
                .for_each(|request_identifier| sink(Event::RequestWithdrawn(request_identifier)));
            drop(connection);
            let _ = process.kill();
            let _ = process.wait();
        });
        Ok(())
    }

    fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome) {
        let Some(origin) = lock(&self.origins).take(request_identifier) else {
            return;
        };
        let _ = origin.connection.send(&Response {
            jsonrpc: JsonRpcVersion::Two,
            id: origin.wire_identifier,
            result: PermissionResult {
                outcome: match outcome {
                    Outcome::Selected(option_identifier) => PermissionOutcome::Selected {
                        option_identifier: option_identifier.0.clone(),
                    },
                    Outcome::Cancelled => PermissionOutcome::Cancelled,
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
        let find = |wire_identifier| lock(origins).find(connection, wire_identifier);
        let Ok(events) = translate(message, remember, find, now()) else {
            return;
        };
        events.into_iter().for_each(|event| sink(event));
    }
}

fn now() -> EpochMilliseconds {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    EpochMilliseconds(u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
}

fn lock(origins: &Mutex<Origins>) -> MutexGuard<'_, Origins> {
    origins.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::time::Duration;

    use blossom_domain::request::PermissionOptionIdentifier;
    use blossom_domain::session::{SessionIdentifier, SessionStatus};

    use super::*;
    use crate::temporary::TemporaryFolder;

    const PATIENCE: Duration = Duration::from_secs(10);

    const FAKE_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"manifest":{"displayName":"Fake","agents":[]}}}'
printf '%s\n' '{"jsonrpc":"2.0","id":7,"method":"session/request_permission","params":{"sessionId":"first","toolCall":{"toolCallId":"call","title":"Run the tests"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
printf '%s\n' '{"jsonrpc":"2.0","id":8,"method":"session/request_permission","params":{"sessionId":"second","toolCall":{"toolCallId":"call","title":"Run the tests"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
[ -z "$2" ] || printf '%s\n' "$2"
read -r answer
case "$answer" in
  *'"id":7'*"$1"*) status=completed ;;
  *) status=failed ;;
esac
printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"%s"}}}\n' "$status"
"#;

    const NEIGHBORLY_ADAPTER: &str = r#"#!/bin/sh
read -r initialize
if command -v neighbor > /dev/null; then status=completed; else status=failed; fi
printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"%s"}}}\n' "$status"
"#;

    const CANCELLATION: &str =
        r#"{"jsonrpc":"2.0","method":"$/cancel_request","params":{"requestId":7}}"#;

    #[test]
    fn an_answer_reaches_the_request_it_resolves() {
        let host = StdioAdapterHost::default();
        let (events, [first, second]) =
            launch(&host, &[r#""outcome":"selected","optionId":"allow""#]);
        assert_ne!(first, second);

        host.answer(
            &first,
            &Outcome::Selected(PermissionOptionIdentifier("allow".to_owned())),
        );

        assert!(is_confirmed(&events));
    }

    #[test]
    fn a_cancellation_reaches_the_request_it_cancels() {
        let host = StdioAdapterHost::default();
        let (events, [first, _]) = launch(&host, &[r#""outcome":"cancelled""#]);

        host.answer(&first, &Outcome::Cancelled);

        assert!(is_confirmed(&events));
    }

    #[test]
    fn a_request_its_adapter_cancels_is_withdrawn_and_answered() {
        let host = StdioAdapterHost::default();
        let (events, [first, _]) = launch(&host, &[r#""outcome":"cancelled""#, CANCELLATION]);

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(Event::RequestWithdrawn(first.clone()))
        );
        host.answer(&first, &Outcome::Cancelled);

        assert!(is_confirmed(&events));
    }

    #[test]
    fn a_request_still_pending_is_withdrawn_when_its_adapter_exits() {
        let host = StdioAdapterHost::default();
        let (events, [answered, pending]) = launch(&host, &[r#""outcome":"cancelled""#]);

        host.answer(&answered, &Outcome::Cancelled);

        assert!(is_confirmed(&events));
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(Event::RequestWithdrawn(pending))
        );
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_command_outside_the_inherited_path_is_found_and_finds_its_neighbors() {
        use std::os::unix::fs::PermissionsExt;

        let home = TemporaryFolder::new("host");
        let folder = home.0.join(".local/bin");
        std::fs::create_dir_all(&folder).unwrap();
        for (name, script) in [("neighbor", "#!/bin/sh\n"), ("adapter", NEIGHBORLY_ADAPTER)] {
            std::fs::write(folder.join(name), script).unwrap();
            std::fs::set_permissions(folder.join(name), std::fs::Permissions::from_mode(0o755))
                .unwrap();
        }
        let host = StdioAdapterHost {
            origins: Arc::default(),
            search_path: SearchPath::new(Some("/usr/bin:/bin".into()), Some(home.0.clone())),
        };
        let (sender, events) = mpsc::channel();

        let launched = host.launch(
            &command("adapter", &[]),
            Arc::new(move |event| {
                let _ = sender.send(event);
            }),
        );

        assert!(launched.is_ok());
        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
    }

    #[test]
    fn a_command_in_no_folder_is_not_launched() {
        let host = StdioAdapterHost::default();

        let launched = host.launch(&command("blossom-absent-adapter", &[]), Arc::new(|_| {}));

        assert!(launched.is_err());
    }

    fn launch(
        host: &StdioAdapterHost,
        script_arguments: &[&str],
    ) -> (Receiver<Event>, [RequestIdentifier; 2]) {
        let (sender, events) = mpsc::channel();
        let arguments: Vec<&str> = ["-c", FAKE_ADAPTER, "adapter"]
            .iter()
            .chain(script_arguments)
            .copied()
            .collect();
        host.launch(
            &command("sh", &arguments),
            Arc::new(move |event| {
                let _ = sender.send(event);
            }),
        )
        .unwrap();
        let raised = [raised_request(&events), raised_request(&events)];
        (events, raised)
    }

    fn command(program: &str, arguments: &[&str]) -> AdapterCommand {
        AdapterCommand {
            program: program.to_owned(),
            arguments: arguments
                .iter()
                .map(|&argument| argument.to_owned())
                .collect(),
            working_directory: PathBuf::from("."),
        }
    }

    fn raised_request(events: &Receiver<Event>) -> RequestIdentifier {
        let Ok(Event::RequestRaised(request)) = events.recv_timeout(PATIENCE) else {
            panic!("the fake adapter raised no request");
        };
        request.identifier
    }

    fn is_confirmed(events: &Receiver<Event>) -> bool {
        let first = SessionIdentifier("first".to_owned());
        matches!(
            events.recv_timeout(PATIENCE),
            Ok(Event::SessionUpdated {
                session_identifier,
                status: SessionStatus::Completed,
                reason: None,
                ..
            }) if session_identifier == first
        )
    }
}
