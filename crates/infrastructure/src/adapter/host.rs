use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, ErrorKind};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_application::adapter::{AdapterIdentifier, StopReason};
use blossom_application::configuration::AdapterCommand;
use blossom_application::event::Event;
use blossom_application::outcome::Outcome;
use blossom_application::ports::{AdapterHost, EventSink};
use blossom_domain::request::RequestIdentifier;
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::envelope::{JsonRpcVersion, Request, Response};
use blossom_protocol::initialize::InitializeParameters;
use blossom_protocol::message::{AdapterMessage, HostRequest};
use blossom_protocol::permission::{PermissionOutcome, PermissionResult};
use serde::Deserialize;
use serde::de::IgnoredAny;

use super::connection::Connection;
use super::origins::Origins;
use super::process::AdapterProcess;
use super::search::SearchPath;
use super::translation::translate;

const INITIALIZE_REQUEST_IDENTIFIER: u64 = 0;
const GRACE_BEFORE_A_KILL: Duration = Duration::from_secs(2);

pub struct StdioAdapterHost {
    working_directory: PathBuf,
    search_path: SearchPath,
    grace: Duration,
    origins: Arc<Mutex<Origins>>,
    processes: Arc<Mutex<HashMap<AdapterIdentifier, Arc<AdapterProcess>>>>,
}

#[derive(Deserialize)]
struct Answer {
    id: u64,
    method: Option<IgnoredAny>,
}

impl StdioAdapterHost {
    pub fn new(working_directory: PathBuf) -> Self {
        Self {
            working_directory,
            search_path: SearchPath::default(),
            grace: GRACE_BEFORE_A_KILL,
            origins: Arc::default(),
            processes: Arc::default(),
        }
    }
}

impl AdapterHost for StdioAdapterHost {
    fn launch(
        &self,
        adapter_identifier: &AdapterIdentifier,
        command: &AdapterCommand,
        sink: EventSink,
    ) -> Result<(), StopReason> {
        let mut child = Command::new(&command.program)
            .args(&command.arguments)
            .current_dir(&self.working_directory)
            .env("PATH", self.search_path.as_os_str())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => StopReason::CommandNotFound,
                _ => StopReason::LaunchFailed,
            })?;
        let connection = Arc::new(Connection::new(child.stdin.take().expect("stdin is piped")));
        let output = child.stdout.take().expect("stdout is piped");
        let process = Arc::new(AdapterProcess::new(Arc::clone(&connection), child));

        if send_initialize(&connection).is_err() {
            process.end();
            return Err(StopReason::LaunchFailed);
        }
        lock(&self.processes).insert(adapter_identifier.clone(), Arc::clone(&process));

        let adapter_identifier = adapter_identifier.clone();
        let origins = Arc::clone(&self.origins);
        let processes = Arc::clone(&self.processes);
        thread::spawn(move || {
            let reason = forward_events(
                BufReader::new(output),
                &adapter_identifier,
                &connection,
                &origins,
                &sink,
            );
            process.end();
            lock(&processes).retain(|_, running| !Arc::ptr_eq(running, &process));
            let withdrawn = lock(&origins).forget(&connection);
            withdrawn
                .into_iter()
                .for_each(|request_identifier| sink(Event::RequestWithdrawn(request_identifier)));
            sink(Event::AdapterStopped {
                adapter_identifier,
                reason,
            });
        });
        Ok(())
    }

    fn stop(&self, adapter_identifier: &AdapterIdentifier) {
        let Some(process) = lock(&self.processes).remove(adapter_identifier) else {
            return;
        };
        process.connection.close();
        let grace = self.grace;
        thread::spawn(move || {
            thread::sleep(grace);
            process.end();
        });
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
    adapter_identifier: &AdapterIdentifier,
    connection: &Arc<Connection>,
    origins: &Mutex<Origins>,
    sink: &EventSink,
) -> StopReason {
    for line in output.lines() {
        let Ok(line) = line else {
            return StopReason::Exited;
        };
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&line) else {
            if is_an_answer_to_initialize(&line) {
                return StopReason::InvalidManifest;
            }
            continue;
        };
        let remember = |wire_identifier| lock(origins).remember(connection, wire_identifier);
        let find = |wire_identifier| lock(origins).find(connection, wire_identifier);
        match translate(adapter_identifier, message, remember, find) {
            Ok(events) => events.into_iter().for_each(|event| sink(event)),
            Err(reason) => return reason,
        }
    }
    StopReason::Exited
}

fn is_an_answer_to_initialize(line: &str) -> bool {
    serde_json::from_str::<Answer>(line)
        .is_ok_and(|answer| answer.id == INITIALIZE_REQUEST_IDENTIFIER && answer.method.is_none())
}

fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};

    use blossom_domain::request::PermissionOptionIdentifier;
    use blossom_domain::session::{SessionIdentifier, SessionStatus};

    use super::*;
    use crate::temporary::TemporaryFolder;

    const PATIENCE: Duration = Duration::from_secs(10);

    const MANIFEST: &str = r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"manifest":{"displayName":"Fake","agents":[]}}}"#;

    const FAKE_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$3"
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

    const PATIENT_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
while read -r line; do :; done
printf '%s\n' '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"completed"}}}'
"#;

    const DEAF_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
exec sleep 600
"#;

    const ANSWERING_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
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
        let host = host();
        let (events, [first, second]) =
            launch(&host, r#""outcome":"selected","optionId":"allow""#, "");
        assert_ne!(first, second);

        host.answer(
            &first,
            &Outcome::Selected(PermissionOptionIdentifier("allow".to_owned())),
        );

        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
    }

    #[test]
    fn a_cancellation_reaches_the_request_it_cancels() {
        let host = host();
        let (events, [first, _]) = launch(&host, r#""outcome":"cancelled""#, "");

        host.answer(&first, &Outcome::Cancelled);

        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
    }

    #[test]
    fn a_request_its_adapter_cancels_is_withdrawn_and_answered() {
        let host = host();
        let (events, [first, _]) = launch(&host, r#""outcome":"cancelled""#, CANCELLATION);

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(Event::RequestWithdrawn(first.clone()))
        );
        host.answer(&first, &Outcome::Cancelled);

        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
    }

    #[test]
    fn an_adapter_that_exits_withdraws_its_requests_and_is_reported_stopped() {
        let host = host();
        let (events, [answered, pending]) = launch(&host, r#""outcome":"cancelled""#, "");

        host.answer(&answered, &Outcome::Cancelled);

        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(Event::RequestWithdrawn(pending))
        );
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn stopping_an_adapter_closes_its_input_and_lets_it_finish() {
        let host = host();
        let events = start(
            &host,
            &command("sh", &["-c", PATIENT_ADAPTER, "adapter", MANIFEST]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.stop(&adapter_identifier());

        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
    }

    #[test]
    fn an_adapter_that_does_not_leave_is_killed_after_the_grace() {
        let host = StdioAdapterHost {
            grace: Duration::from_millis(50),
            ..host()
        };
        let events = start(
            &host,
            &command("sh", &["-c", DEAF_ADAPTER, "adapter", MANIFEST]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.stop(&adapter_identifier());
        host.stop(&adapter_identifier());

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
    }

    #[test]
    fn an_adapter_that_speaks_another_version_is_stopped_and_says_so() {
        let another_version = MANIFEST.replace(r#""protocolVersion":1"#, r#""protocolVersion":2"#);

        assert_eq!(
            reason_after(&another_version),
            StopReason::IncompatibleVersion
        );
    }

    #[test]
    fn an_answer_to_initialize_that_cannot_be_read_stops_the_adapter() {
        for answer in [
            r#"{"jsonrpc":"2.0","id":0,"error":{"code":-32601,"message":"no"}}"#,
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}"#,
        ] {
            assert_eq!(reason_after(answer), StopReason::InvalidManifest);
        }
    }

    #[test]
    fn a_line_the_host_cannot_read_is_skipped_unless_it_answers_initialize() {
        for line in [
            "not json",
            r#"{"jsonrpc":"2.0","id":0,"method":"session/later","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":4,"result":{}}"#,
        ] {
            assert_eq!(reason_after(line), StopReason::Exited);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_command_outside_the_inherited_path_is_found_and_finds_its_neighbors() {
        let home = TemporaryFolder::new("host");
        let folder = home.0.join(".local/bin");
        std::fs::create_dir_all(&folder).unwrap();
        write_script(&folder.join("neighbor"), "#!/bin/sh\n", 0o755);
        write_script(&folder.join("adapter"), NEIGHBORLY_ADAPTER, 0o755);
        let host = StdioAdapterHost {
            search_path: SearchPath::new(Some("/usr/bin:/bin".into()), Some(home.0.clone())),
            ..host()
        };

        let events = start(&host, &command("adapter", &[]));

        assert_eq!(events.recv_timeout(PATIENCE), Ok(confirmation()));
    }

    #[cfg(unix)]
    #[test]
    fn a_command_is_started_in_the_folder_of_the_configuration() {
        let folder = TemporaryFolder::new("folder");
        std::fs::create_dir_all(folder.0.join("scripts")).unwrap();
        write_script(&folder.0.join("scripts/adapter"), NEIGHBORLY_ADAPTER, 0o755);
        let host = StdioAdapterHost::new(folder.0.clone());

        let events = start(&host, &command("scripts/adapter", &[]));

        assert!(events.recv_timeout(PATIENCE).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_launch_that_fails_says_whether_the_command_was_found() {
        let folder = TemporaryFolder::new("refused");
        write_script(&folder.0.join("adapter"), NEIGHBORLY_ADAPTER, 0o644);
        let host = StdioAdapterHost::new(folder.0.clone());
        let launch = |program| {
            host.launch(
                &adapter_identifier(),
                &command(program, &[]),
                Arc::new(|_| {}),
            )
        };

        assert_eq!(
            launch("blossom-absent-adapter"),
            Err(StopReason::CommandNotFound)
        );
        assert_eq!(launch("./absent"), Err(StopReason::CommandNotFound));
        assert_eq!(launch("./adapter"), Err(StopReason::LaunchFailed));
    }

    fn host() -> StdioAdapterHost {
        StdioAdapterHost::new(PathBuf::from("."))
    }

    fn launch(
        host: &StdioAdapterHost,
        expected_answer: &str,
        extra_line: &str,
    ) -> (Receiver<Event>, [RequestIdentifier; 2]) {
        let events = start(
            host,
            &command(
                "sh",
                &[
                    "-c",
                    FAKE_ADAPTER,
                    "adapter",
                    expected_answer,
                    extra_line,
                    MANIFEST,
                ],
            ),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));
        let raised = [raised_request(&events), raised_request(&events)];
        (events, raised)
    }

    fn start(host: &StdioAdapterHost, command: &AdapterCommand) -> Receiver<Event> {
        let (sender, events) = mpsc::channel();
        host.launch(
            &adapter_identifier(),
            command,
            Arc::new(move |event| {
                let _ = sender.send(event);
            }),
        )
        .unwrap();
        events
    }

    fn reason_after(first_line: &str) -> StopReason {
        let events = start(
            &host(),
            &command("sh", &["-c", ANSWERING_ADAPTER, "adapter", first_line]),
        );
        let Ok(Event::AdapterStopped { reason, .. }) = events.recv_timeout(PATIENCE) else {
            panic!("the adapter was not stopped first");
        };
        reason
    }

    #[cfg(unix)]
    fn write_script(path: &std::path::Path, script: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt;

        std::fs::write(path, script).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    fn command(program: &str, arguments: &[&str]) -> AdapterCommand {
        AdapterCommand {
            program: program.to_owned(),
            arguments: arguments
                .iter()
                .map(|&argument| argument.to_owned())
                .collect(),
        }
    }

    fn adapter_identifier() -> AdapterIdentifier {
        AdapterIdentifier("1".to_owned())
    }

    fn raised_request(events: &Receiver<Event>) -> RequestIdentifier {
        let Ok(Event::RequestRaised(request)) = events.recv_timeout(PATIENCE) else {
            panic!("the fake adapter raised no request");
        };
        request.identifier
    }

    fn connected() -> Event {
        Event::AdapterConnected {
            adapter_identifier: adapter_identifier(),
            display_name: "Fake".to_owned(),
            agent_identifiers: Vec::new(),
        }
    }

    fn stopped(reason: StopReason) -> Event {
        Event::AdapterStopped {
            adapter_identifier: adapter_identifier(),
            reason,
        }
    }

    fn confirmation() -> Event {
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Completed,
        }
    }
}
