use std::collections::HashMap;
use std::io::{BufRead, BufReader, ErrorKind};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use blossom_application::acting::{ActionAnswer, ActionIdentifier, Approval, Refusal, SessionCall};
use blossom_application::adapter::{AdapterIdentifier, LaunchNumber, StopReason};
use blossom_application::changed::ChangesRead;
use blossom_application::configuration::AdapterSource;
use blossom_application::event::Event;
use blossom_application::outcome::Outcome;
use blossom_application::package::PackageTrust;
use blossom_application::ports::{AdapterHost, AdapterPackages, EventSink};
use blossom_domain::agent::AgentIdentifier;
use blossom_domain::request::RequestIdentifier;
use blossom_domain::time::EpochMilliseconds;
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::acting::{
    self, ContentBlock, NewSessionParameters, PromptParameters, SessionTarget,
};
use blossom_protocol::changes::ChangesParameters;
use blossom_protocol::envelope::{JsonRpcVersion, Notification, Request};
use blossom_protocol::initialize::InitializeParameters;
use blossom_protocol::limits::LimitsParameters;
use blossom_protocol::message::{AdapterMessage, HostNotification, HostRequest};
use serde::Deserialize;
use serde::de::IgnoredAny;

use super::alarm::Alarm;
use super::awaited::AwaitedCall;
use super::calls::Calls;
use super::connection::Connection;
use super::folder::usable;
use super::origins::Origins;
use super::output::{AdapterOutput, OutputLine};
use super::pace::Pace;
use super::process::AdapterProcess;
use super::reply::Reply;
use super::search::SearchPath;
use super::translation::translate;

const INITIALIZE_REQUEST_IDENTIFIER: u64 = 0;
const GRACE_BEFORE_A_KILL: Duration = Duration::from_secs(2);
const PATIENCE_FOR_A_MANIFEST: Duration = Duration::from_secs(30);
const PATIENCE_FOR_AN_ANSWER: Duration = Duration::from_secs(30);
const BURST_OF_MESSAGES: u32 = 1000;
const MESSAGES_PER_SECOND: u32 = 500;
const MOST_UNWRITTEN_BYTES: usize = 4 << 20;
const OPTIONS_OF_THE_RUNTIME: &str = "BUN_OPTIONS";

pub struct StdioAdapterHost {
    working_directory: PathBuf,
    packages: Arc<dyn AdapterPackages>,
    search_path: SearchPath,
    grace: Duration,
    patience_for_a_manifest: Duration,
    patience_for_an_answer: Duration,
    burst_of_messages: u32,
    messages_per_second: u32,
    most_unwritten_bytes: usize,
    origins: Arc<Mutex<Origins>>,
    processes: Arc<Mutex<HashMap<LaunchNumber, Arc<AdapterProcess>>>>,
    calls: Arc<Mutex<HashMap<LaunchNumber, Arc<Calls>>>>,
    home: Option<PathBuf>,
    alarm: Alarm,
}

#[derive(Deserialize)]
struct Answer {
    id: u64,
    method: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct VersionedAnswer {
    result: AnsweredVersion,
}

#[derive(Deserialize)]
struct AnsweredVersion {
    #[serde(rename = "protocolVersion")]
    protocol_version: u32,
}

impl StdioAdapterHost {
    pub fn new(working_directory: PathBuf, packages: Arc<dyn AdapterPackages>) -> Self {
        Self {
            working_directory,
            packages,
            search_path: SearchPath::default(),
            grace: GRACE_BEFORE_A_KILL,
            patience_for_a_manifest: PATIENCE_FOR_A_MANIFEST,
            patience_for_an_answer: PATIENCE_FOR_AN_ANSWER,
            burst_of_messages: BURST_OF_MESSAGES,
            messages_per_second: MESSAGES_PER_SECOND,
            most_unwritten_bytes: MOST_UNWRITTEN_BYTES,
            origins: Arc::default(),
            processes: Arc::default(),
            calls: Arc::default(),
            home: std::env::home_dir(),
            alarm: Alarm::default(),
        }
    }

    fn end_if_overflowed(&self, connection: &Arc<Connection>) {
        if !connection.has_overflowed() {
            return;
        }
        let overflowed = lock(&self.processes)
            .values()
            .find(|process| Arc::ptr_eq(&process.connection, connection))
            .cloned();
        if let Some(process) = overflowed {
            process.end();
        }
    }

    fn give_up_unless_answered(&self, calls: &Arc<Calls>, wire_identifier: u64) {
        let calls = Arc::clone(calls);
        let patience = self.patience_for_an_answer;
        thread::spawn(move || {
            thread::sleep(patience);
            if let Some(call) = calls.take(wire_identifier) {
                (calls.sink)(vec![call.given_up()]);
            }
        });
    }
}

impl AdapterHost for StdioAdapterHost {
    fn launch(
        &self,
        launch_number: LaunchNumber,
        adapter_identifier: &AdapterIdentifier,
        source: &AdapterSource,
        trust: &PackageTrust,
        sink: EventSink,
    ) -> Result<(), StopReason> {
        let mut process = match source {
            AdapterSource::Command(command) => {
                let mut process = Command::new(&command.program);
                process.args(&command.arguments);
                process
            }
            AdapterSource::Package {
                identifier,
                arguments,
            } => {
                let package = self
                    .packages
                    .resolve(identifier, trust)
                    .ok_or(StopReason::PackageNotFound)?;
                if trust.is_revoked(&package) {
                    return Err(StopReason::Revoked);
                }
                let mut process = Command::new(&package.command.program);
                process
                    .args(&package.command.arguments)
                    .args(arguments)
                    .env_remove(OPTIONS_OF_THE_RUNTIME);
                process
            }
        };
        let mut child = process
            .current_dir(&self.working_directory)
            .env("PATH", self.search_path.as_os_str())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => StopReason::CommandNotFound,
                _ => StopReason::LaunchFailed,
            })?;
        let connection = Arc::new(Connection::open(
            child.stdin.take().expect("stdin is piped"),
            self.most_unwritten_bytes,
        ));
        let output = child.stdout.take().expect("stdout is piped");
        let process = AdapterProcess::start(Arc::clone(&connection), child)
            .ok_or(StopReason::LaunchFailed)?;
        send_initialize(&connection);
        lock(&self.processes).insert(launch_number, Arc::clone(&process));
        let calls = Arc::new(Calls::new(Arc::clone(&connection), Arc::clone(&sink)));
        lock(&self.calls).insert(launch_number, Arc::clone(&calls));
        let awaited = Arc::clone(&process);
        let deadline = Instant::now() + self.patience_for_a_manifest;
        thread::spawn(move || awaited.end_unless_introduced_by(deadline));

        let adapter_identifier = adapter_identifier.clone();
        let origins = Arc::clone(&self.origins);
        let processes = Arc::clone(&self.processes);
        let every_call = Arc::clone(&self.calls);
        let pace = Pace::new(self.burst_of_messages, self.messages_per_second);
        thread::spawn(move || {
            let reason = forward_events(
                BufReader::new(output),
                pace,
                &adapter_identifier,
                &process,
                &origins,
                &calls,
                &sink,
            );
            process.end();
            let reason = if connection.has_overflowed() {
                StopReason::StoppedReading
            } else if reason == StopReason::Exited && process.is_introduction_overdue() {
                StopReason::ManifestOverdue
            } else {
                reason
            };
            lock(&processes).remove(&launch_number);
            lock(&every_call).remove(&launch_number);
            let withdrawn = lock(&origins).forget(&connection);
            let withdrawals = withdrawn.into_iter().map(Event::RequestWithdrawn);
            let stopped = Event::AdapterStopped {
                adapter_identifier,
                reason,
            };
            sink(withdrawals.chain([stopped]).collect());
        });
        Ok(())
    }

    fn end(&self, launch_number: LaunchNumber) {
        let Some(process) = lock(&self.processes).get(&launch_number).cloned() else {
            return;
        };
        if !process.begins_to_end() {
            return;
        }
        process.connection.close();
        let deadline = Instant::now() + self.grace;
        thread::spawn(move || process.end_by(deadline));
    }

    fn shut_down(&self) {
        let processes: Vec<Arc<AdapterProcess>> = lock(&self.processes).values().cloned().collect();
        for process in &processes {
            process.connection.close();
        }
        let deadline = Instant::now() + self.grace;
        for process in &processes {
            process.end_by(deadline);
        }
    }

    fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome) {
        let Some(origin) = lock(&self.origins).take(request_identifier) else {
            return;
        };
        origin
            .reply
            .send(&origin.connection, origin.wire_identifier, outcome);
        self.end_if_overflowed(&origin.connection);
    }

    fn act(&self, launch_number: LaunchNumber, call: SessionCall) {
        let Some(calls) = lock(&self.calls).get(&launch_number).cloned() else {
            return;
        };
        let request = |call: HostRequest, awaited: AwaitedCall| {
            let wire_identifier = calls.issue(awaited);
            calls.connection.send(&Request {
                jsonrpc: JsonRpcVersion::Two,
                id: wire_identifier,
                call,
            });
            wire_identifier
        };
        match call {
            SessionCall::Start {
                action_identifier,
                agent_identifier,
                folder,
                approval,
            } => {
                let Some(folder) = usable(Path::new(folder.path()), self.home.as_deref()) else {
                    (calls.sink)(vec![refused(action_identifier, Refusal::UnusableFolder)]);
                    return;
                };
                let parameters = NewSessionParameters {
                    agent_identifier,
                    folder,
                    approval: match approval {
                        Approval::AskBeforeCommands => acting::Approval::AskBeforeCommands,
                        Approval::AskBeforeEdits => acting::Approval::AskBeforeEdits,
                    },
                };
                let wire_identifier = request(
                    HostRequest::NewSession(parameters),
                    AwaitedCall::Start(action_identifier),
                );
                self.give_up_unless_answered(&calls, wire_identifier);
            }
            SessionCall::Prompt {
                action_identifier,
                session_identifier,
                prompt,
            } => {
                let parameters = PromptParameters {
                    session_identifier,
                    prompt: vec![ContentBlock::Text {
                        text: prompt.text().to_owned(),
                    }],
                };
                request(
                    HostRequest::Prompt(parameters),
                    AwaitedCall::Prompt(action_identifier),
                );
            }
            SessionCall::Cancel { session_identifier } => {
                calls.connection.send(&Notification {
                    jsonrpc: JsonRpcVersion::Two,
                    call: HostNotification::Cancel(SessionTarget { session_identifier }),
                });
            }
            SessionCall::Close {
                action_identifier,
                session_identifier,
            } => {
                let wire_identifier = request(
                    HostRequest::CloseSession(SessionTarget { session_identifier }),
                    AwaitedCall::Close(action_identifier),
                );
                self.give_up_unless_answered(&calls, wire_identifier);
            }
        }
        self.end_if_overflowed(&calls.connection);
    }

    fn read_limits(&self, launch_number: LaunchNumber, agent_identifier: &AgentIdentifier) {
        let Some(calls) = lock(&self.calls).get(&launch_number).cloned() else {
            return;
        };
        let wire_identifier = calls.issue(AwaitedCall::Limits(agent_identifier.clone()));
        calls.connection.send(&Request {
            jsonrpc: JsonRpcVersion::Two,
            id: wire_identifier,
            call: HostRequest::ReadLimits(LimitsParameters {
                agent_identifier: agent_identifier.0.clone(),
            }),
        });
        self.give_up_unless_answered(&calls, wire_identifier);
        self.end_if_overflowed(&calls.connection);
    }

    fn read_changes(&self, launch_number: LaunchNumber, read: &ChangesRead) {
        let Some(calls) = lock(&self.calls).get(&launch_number).cloned() else {
            return;
        };
        let wire_identifier = calls.issue(AwaitedCall::Changes(read.session_identifier.clone()));
        calls.connection.send(&Request {
            jsonrpc: JsonRpcVersion::Two,
            id: wire_identifier,
            call: HostRequest::ReadChanges(ChangesParameters {
                session_identifier: read.session_identifier.0.clone(),
                since: Some(read.since.0),
            }),
        });
        self.give_up_unless_answered(&calls, wire_identifier);
        self.end_if_overflowed(&calls.connection);
    }

    fn schedule_limits(&self, at: Option<EpochMilliseconds>, sink: EventSink) {
        self.alarm.set(at, sink);
    }
}

fn refused(action_identifier: ActionIdentifier, refusal: Refusal) -> Event {
    Event::ActionAnswered {
        action_identifier,
        answer: ActionAnswer::Refused(refusal),
    }
}

fn send_initialize(connection: &Connection) {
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
    mut pace: Pace,
    adapter_identifier: &AdapterIdentifier,
    process: &AdapterProcess,
    origins: &Mutex<Origins>,
    calls: &Calls,
    sink: &EventSink,
) -> StopReason {
    let connection = &process.connection;
    let mut output = AdapterOutput::new(output);
    loop {
        if connection.has_overflowed() {
            return StopReason::StoppedReading;
        }
        pace.wait_for_a_turn();
        let line = match output.next_line() {
            OutputLine::Readable(line) => line,
            OutputLine::Unreadable => continue,
            OutputLine::Ended => return StopReason::Exited,
        };
        let Ok(message) = serde_json::from_str::<AdapterMessage>(line) else {
            if let Some(answered) = calls.answer(line) {
                sink(vec![answered]);
                continue;
            }
            match reason_to_stop_at(line) {
                Some(reason) => return reason,
                None => continue,
            }
        };
        if matches!(message, AdapterMessage::Response(_)) {
            process.receive_introduction();
        }
        let remember =
            |wire_identifier, reply| lock(origins).remember(connection, wire_identifier, reply);
        let find = |wire_identifier| lock(origins).find(connection, wire_identifier);
        let refuse = |wire_identifier, reply: Reply| {
            reply.send(connection, wire_identifier, &Outcome::Cancelled);
        };
        match translate(adapter_identifier, message, remember, find, refuse, now()) {
            Ok(events) => sink(events),
            Err(reason) => return reason,
        }
    }
}

pub(super) fn now() -> EpochMilliseconds {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    EpochMilliseconds(u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
}

fn reason_to_stop_at(unreadable_line: &str) -> Option<StopReason> {
    let answer = serde_json::from_str::<Answer>(unreadable_line).ok()?;
    let answers_initialize = answer.id == INITIALIZE_REQUEST_IDENTIFIER && answer.method.is_none();
    let speaks_another_version = serde_json::from_str::<VersionedAnswer>(unreadable_line)
        .is_ok_and(|answer| answer.result.protocol_version != PROTOCOL_VERSION);
    answers_initialize.then_some(if speaks_another_version {
        StopReason::IncompatibleVersion
    } else {
        StopReason::InvalidManifest
    })
}

fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};

    use blossom_domain::request::OptionIdentifier;
    use blossom_domain::session::{SessionIdentifier, SessionStatus};

    use blossom_application::acting::{Folder, Prompt};
    use blossom_application::configuration::AdapterCommand;
    use blossom_application::limits::{LimitWindow, LimitsReading};
    use blossom_application::package::PackageIdentifier;
    use blossom_application::signal::Signal;

    use super::*;
    use crate::package::PackageFolders;
    use crate::package::fixture::write_package;
    use crate::temporary::TemporaryFolder;

    const PATIENCE: Duration = Duration::from_secs(10);
    const NEVER: Duration = Duration::from_secs(3600);
    const FIRST: LaunchNumber = LaunchNumber(1);
    const SECOND: LaunchNumber = LaunchNumber(2);

    const MANIFEST: &str = r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"manifest":{"displayName":"Fake","agents":[]}}}"#;

    const WORKING: &str = r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"working"}}}"#;

    const COMPLETED: &str = r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"completed"}}}"#;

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
printf '%s\n' "$2"
"#;

    const DEAF_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
exec sleep 600
"#;

    const PARENT_ADAPTER: &str = r#"
read -r initialize
sleep 600 &
printf '%s' "$!" > "$2"
printf '%s\n' "$1"
[ -z "$3" ] || exit 0
while read -r line; do :; done
"#;

    const UNREADABLE_ADAPTER: &str = r#"
read -r initialize
printf '\377\376\n'
printf '%s\n' "$1"
"#;

    const SILENT_ADAPTER: &str = r#"
read -r initialize
exec sleep 600
"#;

    const TWO_LINE_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
printf '%s\n' "$2"
"#;

    const TALKATIVE_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
count=0
while [ "$count" -lt 60 ]; do
  printf '%s\n' "$2"
  count=$((count + 1))
done
"#;

    const ASKING_DEAF_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
count=1
while [ "$count" -le 40 ]; do
  printf '{"jsonrpc":"2.0","id":%s,"method":"session/request_permission","params":{"sessionId":"first","toolCall":{"toolCallId":"call","title":"Run the tests"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}\n' "$count"
  count=$((count + 1))
done
exec sleep 600
"#;

    const UNASKABLE_DEAF_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
count=1
while [ "$count" -le 3000 ]; do
  printf '{"jsonrpc":"2.0","id":%s,"method":"elicitation/create","params":{"sessionId":"first","mode":"url","elicitationId":"login","url":"https://example.com","message":"Sign in"}}\n' "$count"
  count=$((count + 1))
done
exec sleep 600
"#;

    const NEIGHBORLY_ADAPTER: &str = r#"#!/bin/sh
read -r initialize
if command -v neighbor > /dev/null; then status=completed; else status=failed; fi
printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"%s"}}}\n' "$status"
"#;

    const PACKAGE_RUNTIME: &str = r#"#!/bin/sh
[ "$1 $2 $3" = "--no-env-file --config=/dev/null --no-install" ] || exit 1
shift 3
exec /bin/sh "$@"
"#;

    const PACKAGED_ADAPTER: &str = r#"
read -r initialize
case "$0 $1 $#" in
  */Contents/Resources/adapters/claude/main.js' you/app 1') status=completed ;;
  *) status=failed ;;
esac
printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"%s"}}}\n' "$status"
"#;

    const LIMITED_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
read -r request
case "$request" in
  *'"method":"limits/read","params":{"agentId":"codex"}'*) ;;
  *) exit 1 ;;
esac
identifier=${request#*\"id\":}
identifier=${identifier%%,*}
printf '{"jsonrpc":"2.0","id":%s,"result":{"status":"read","windows":[{"bucket":"codex","usedPercent":62.4,"windowMinutes":300,"resetsAt":1796131800}]}}\n' "$identifier"
while read -r line; do :; done
"#;

    const CHANGED_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
read -r request
case "$request" in
  *'"method":"changes/read","params":{"sessionId":"first","since":1700000000000}'*) ;;
  *) exit 1 ;;
esac
identifier=${request#*\"id\":}
identifier=${identifier%%,*}
printf '{"jsonrpc":"2.0","id":%s,"result":{"changes":{"files":[{"name":"/Users/you/blossom/reducer.rs","change":"modified","added":48,"removed":12}],"unlisted":2,"added":96,"removed":31}}}\n' "$identifier"
while read -r line; do :; done
"#;

    const CANCELLATION: &str =
        r#"{"jsonrpc":"2.0","method":"$/cancel_request","params":{"requestId":7}}"#;

    const ASKING_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
printf '%s\n' '{"jsonrpc":"2.0","id":9,"method":"elicitation/create","params":{"sessionId":"first","mode":"form","message":"Which database?","requestedSchema":{"type":"object","properties":{"database":{"type":"string","oneOf":[{"const":"postgres","title":"Postgres"},{"const":"sqlite","title":"SQLite"}]}}}}}'
printf '%s\n' '{"jsonrpc":"2.0","id":10,"method":"elicitation/create","params":{"sessionId":"first","mode":"url","elicitationId":"login","url":"https://example.com","message":"Sign in"}}'
printf '%s\n' "$3"
read -r refusal
read -r answer
case "$refusal $answer" in
  *'"id":10,"result":{"action":"cancel"}'*'"id":9,"result":'"$2"*) status=completed ;;
  *) status=failed ;;
esac
printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"first","update":{"sessionUpdate":"status_update","status":"%s"}}}\n' "$status"
"#;

    const ACTING_ADAPTER: &str = r#"
read -r initialize
printf '%s\n' "$1"
while read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"session/new"'*'"agentId":"aurora","cwd":"'"$2"'","approval":"ask_before_edits"'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"sessionId":"owned"}}\n' "$id" ;;
    *'"method":"session/prompt"'*'"prompt":[{"type":"text","text":"Run the tests"}]'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"stopReason":"end_turn"}}\n' "$id" ;;
    *'"method":"session/prompt"'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"stopReason":"later"}}\n' "$id" ;;
    *'"method":"session/cancel","params":{"sessionId":"owned"}'*)
      printf '%s\n' "$3" ;;
    *'"method":"session/close"'*)
      printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32010,"message":"held"}}\n' "$id" ;;
  esac
done
"#;

    #[test]
    fn each_call_on_a_session_reaches_the_adapter_and_its_answer_comes_back() {
        let folder = TemporaryFolder::new("acting");
        let project = std::fs::canonicalize(&folder.0).unwrap();
        let project = project.to_str().unwrap();
        let host = host();
        let events = start(
            &host,
            FIRST,
            &script(ACTING_ADAPTER, &[MANIFEST, project, COMPLETED]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));
        let prompt = |action_identifier: u64, text: &str| SessionCall::Prompt {
            action_identifier: ActionIdentifier(action_identifier),
            session_identifier: "owned".to_owned(),
            prompt: Prompt::typed(text).unwrap(),
        };

        host.act(
            FIRST,
            SessionCall::Start {
                action_identifier: ActionIdentifier(1),
                agent_identifier: "aurora".to_owned(),
                folder: Folder::chosen(project).unwrap(),
                approval: Approval::AskBeforeEdits,
            },
        );
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(answered(
                1,
                ActionAnswer::Started(SessionIdentifier("owned".to_owned()))
            ))
        );

        host.act(FIRST, prompt(2, "Run the tests"));
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(answered(2, ActionAnswer::Ended))
        );

        host.act(FIRST, prompt(3, "Then commit"));
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(answered(3, ActionAnswer::Refused(Refusal::Refused)))
        );

        host.act(
            FIRST,
            SessionCall::Cancel {
                session_identifier: "owned".to_owned(),
            },
        );
        assert!(is_confirmed(&events));

        host.act(
            FIRST,
            SessionCall::Close {
                action_identifier: ActionIdentifier(4),
                session_identifier: "owned".to_owned(),
            },
        );
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(answered(4, ActionAnswer::Refused(Refusal::Held)))
        );
        host.shut_down();
    }

    #[test]
    fn a_folder_that_cannot_be_used_is_refused_before_the_adapter_hears_of_it() {
        let host = host();
        let events = start(&host, FIRST, &script(ACTING_ADAPTER, &[MANIFEST, "", ""]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.act(
            FIRST,
            SessionCall::Start {
                action_identifier: ActionIdentifier(1),
                agent_identifier: "aurora".to_owned(),
                folder: Folder::chosen("/nonexistent/blossom").unwrap(),
                approval: Approval::AskBeforeCommands,
            },
        );

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(answered(1, ActionAnswer::Refused(Refusal::UnusableFolder)))
        );
        host.shut_down();
    }

    #[test]
    fn a_start_or_a_close_left_unanswered_is_given_up_and_a_prompt_waits_for_its_turn() {
        let folder = TemporaryFolder::new("unanswered");
        let host = StdioAdapterHost {
            patience_for_an_answer: Duration::from_millis(100),
            grace: Duration::from_millis(50),
            ..host()
        };
        let events = start(&host, FIRST, &script(DEAF_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.act(
            FIRST,
            SessionCall::Prompt {
                action_identifier: ActionIdentifier(1),
                session_identifier: "owned".to_owned(),
                prompt: Prompt::typed("Run the tests").unwrap(),
            },
        );
        host.act(
            FIRST,
            SessionCall::Start {
                action_identifier: ActionIdentifier(2),
                agent_identifier: "aurora".to_owned(),
                folder: Folder::chosen(folder.0.to_str().unwrap()).unwrap(),
                approval: Approval::AskBeforeCommands,
            },
        );

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(answered(2, ActionAnswer::Refused(Refusal::Unanswered)))
        );
        assert_eq!(
            events.recv_timeout(Duration::from_millis(300)),
            Err(RecvTimeoutError::Timeout)
        );
        host.shut_down();
    }

    #[test]
    fn a_reading_of_changes_names_its_session_and_comes_back_without_folders() {
        let host = host();
        let events = start(&host, FIRST, &script(CHANGED_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.read_changes(
            FIRST,
            &ChangesRead {
                session_identifier: SessionIdentifier("first".to_owned()),
                since: EpochMilliseconds(1_700_000_000_000),
            },
        );

        let Ok(Event::ChangesRead {
            session_identifier,
            changes: Some(changes),
        }) = events.recv_timeout(PATIENCE)
        else {
            panic!("the fake adapter read no changes");
        };
        assert_eq!(session_identifier, SessionIdentifier("first".to_owned()));
        assert_eq!(changes.files()[0].name, "reducer.rs");
        assert_eq!(changes.files()[0].lines, Some((48, 12)));
        assert_eq!(changes.file_count(), 3);
        host.shut_down();
    }

    #[test]
    fn a_reading_of_limits_reaches_the_agent_that_was_asked() {
        let host = host();
        let events = start(&host, FIRST, &script(LIMITED_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.read_limits(FIRST, &AgentIdentifier("codex".to_owned()));

        let Ok(Event::LimitsRead {
            agent_identifier,
            reading,
            ..
        }) = events.recv_timeout(PATIENCE)
        else {
            panic!("the fake adapter read no limits");
        };
        assert_eq!(agent_identifier, AgentIdentifier("codex".to_owned()));
        assert_eq!(
            reading,
            LimitsReading::Read(vec![LimitWindow {
                bucket: "codex".to_owned(),
                used_percent: 62,
                window_minutes: 300,
                resets_at: EpochMilliseconds(1_796_131_800_000),
            }])
        );
    }

    #[test]
    fn a_reading_of_limits_left_unanswered_fails_after_the_patience() {
        let host = StdioAdapterHost {
            patience_for_an_answer: Duration::from_millis(100),
            ..host()
        };
        let events = start(
            &host,
            FIRST,
            &script(PATIENT_ADAPTER, &[MANIFEST, COMPLETED]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.read_limits(FIRST, &AgentIdentifier("codex".to_owned()));

        assert!(matches!(
            events.recv_timeout(PATIENCE),
            Ok(Event::LimitsRead {
                reading: LimitsReading::Failed,
                ..
            })
        ));
    }

    #[test]
    fn the_alarm_rings_once_its_moment_has_come_and_not_once_it_is_withdrawn() {
        let host = host();
        let (sender, rang) = mpsc::channel();
        let sink: EventSink = Arc::new(move |events| {
            for event in events {
                let _ = sender.send(event);
            }
        });

        host.schedule_limits(Some(EpochMilliseconds(now().0 + 50)), Arc::clone(&sink));
        assert!(matches!(
            rang.recv_timeout(PATIENCE),
            Ok(Event::SignalReceived(Signal::AlarmRang { .. }))
        ));
        host.schedule_limits(Some(EpochMilliseconds(now().0 + 200)), Arc::clone(&sink));
        host.schedule_limits(None, sink);
        assert_eq!(
            rang.recv_timeout(Duration::from_millis(600)),
            Err(RecvTimeoutError::Timeout)
        );
    }

    #[test]
    fn a_question_is_answered_with_the_chosen_value_and_one_it_cannot_ask_is_cancelled() {
        for (outcome, expected_result) in [
            (
                Outcome::Selected(OptionIdentifier("sqlite".to_owned())),
                r#"{"action":"accept","content":{"database":"sqlite"}}"#,
            ),
            (Outcome::Cancelled, r#"{"action":"cancel"}"#),
        ] {
            let host = host();
            let events = start(
                &host,
                FIRST,
                &script(ASKING_ADAPTER, &[MANIFEST, expected_result, WORKING]),
            );
            assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));
            let question = raised_request(&events);
            assert!(matches!(
                events.recv_timeout(PATIENCE),
                Ok(Event::SessionUpdated {
                    status: SessionStatus::Working,
                    ..
                })
            ));

            host.answer(&question, &outcome);

            assert!(is_confirmed(&events), "{expected_result}");
        }
    }

    #[test]
    fn an_answer_reaches_the_request_it_resolves() {
        let host = host();
        let (events, [first, second]) =
            launch(&host, r#""outcome":"selected","optionId":"allow""#, "");
        assert_ne!(first, second);

        host.answer(
            &first,
            &Outcome::Selected(OptionIdentifier("allow".to_owned())),
        );

        assert!(is_confirmed(&events));
    }

    #[test]
    fn a_cancellation_reaches_the_request_it_cancels() {
        let host = host();
        let (events, [first, _]) = launch(&host, r#""outcome":"cancelled""#, "");

        host.answer(&first, &Outcome::Cancelled);

        assert!(is_confirmed(&events));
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

        assert!(is_confirmed(&events));
    }

    #[test]
    fn an_adapter_that_exits_withdraws_its_requests_and_is_reported_stopped() {
        let host = host();
        let (events, [answered, pending]) = launch(&host, r#""outcome":"cancelled""#, "");

        host.answer(&answered, &Outcome::Cancelled);

        assert!(is_confirmed(&events));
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
    fn ending_a_launch_closes_its_input_and_lets_the_adapter_finish() {
        let host = StdioAdapterHost {
            grace: NEVER,
            ..host()
        };
        let events = start(
            &host,
            FIRST,
            &script(PATIENT_ADAPTER, &[MANIFEST, COMPLETED]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.end(FIRST);

        assert!(is_confirmed(&events));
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
        let events = start(&host, FIRST, &script(DEAF_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        host.end(FIRST);
        host.end(FIRST);

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
    }

    #[test]
    fn ending_a_launch_leaves_the_next_one_of_the_same_adapter_running() {
        let host = StdioAdapterHost {
            grace: NEVER,
            ..host()
        };
        let first = start(&host, FIRST, &script(PATIENT_ADAPTER, &[MANIFEST, ""]));
        let second = start(
            &host,
            SECOND,
            &script(PATIENT_ADAPTER, &[MANIFEST, COMPLETED]),
        );
        assert_eq!(first.recv_timeout(PATIENCE), Ok(connected()));
        assert_eq!(second.recv_timeout(PATIENCE), Ok(connected()));

        host.end(FIRST);
        assert_eq!(
            first.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
        host.end(FIRST);
        assert_eq!(
            second.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        );

        host.end(SECOND);
        assert!(is_confirmed(&second));
    }

    #[test]
    fn an_adapter_that_exits_by_itself_takes_what_it_started_with_it() {
        let folder = TemporaryFolder::new("orphan");
        let child = folder.0.join("child");
        let events = start(&host(), FIRST, &parent(&child, true));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
        assert!(has_ended(&child));
    }

    #[test]
    fn shutting_down_ends_every_adapter_and_what_it_started() {
        let folder = TemporaryFolder::new("shutdown");
        let child = folder.0.join("child");
        let host = StdioAdapterHost {
            grace: Duration::from_millis(300),
            ..host()
        };
        let patient = start(&host, FIRST, &parent(&child, false));
        let deaf = start(&host, SECOND, &script(DEAF_ADAPTER, &[MANIFEST]));
        assert_eq!(patient.recv_timeout(PATIENCE), Ok(connected()));
        assert_eq!(deaf.recv_timeout(PATIENCE), Ok(connected()));

        let began = Instant::now();
        host.shut_down();

        assert!(began.elapsed() < PATIENCE);
        assert_eq!(
            patient.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
        assert_eq!(deaf.recv_timeout(PATIENCE), Ok(stopped(StopReason::Exited)));
        assert!(has_ended(&child));
    }

    #[test]
    fn an_adapter_that_does_not_introduce_itself_in_time_is_stopped_and_says_so() {
        let host = StdioAdapterHost {
            patience_for_a_manifest: Duration::from_millis(100),
            ..host()
        };

        let events = start(&host, FIRST, &script(SILENT_ADAPTER, &[]));

        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::ManifestOverdue))
        );
    }

    #[test]
    fn an_adapter_that_introduced_itself_in_time_is_left_running() {
        let host = StdioAdapterHost {
            grace: Duration::from_millis(50),
            patience_for_a_manifest: Duration::from_secs(3),
            ..host()
        };
        let events = start(&host, FIRST, &script(DEAF_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        let after_the_patience = events.recv_timeout(Duration::from_millis(3500));
        host.shut_down();

        assert_eq!(after_the_patience, Err(RecvTimeoutError::Timeout));
        assert_eq!(
            events.recv_timeout(PATIENCE),
            Ok(stopped(StopReason::Exited))
        );
    }

    #[test]
    fn an_adapter_that_speaks_another_version_is_stopped_and_says_so() {
        let another_version = MANIFEST.replace(r#""protocolVersion":1"#, r#""protocolVersion":2"#);

        for answer in [
            another_version.as_str(),
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":2,"capabilities":{}}}"#,
        ] {
            assert_eq!(
                first_event_after(answer),
                stopped(StopReason::IncompatibleVersion)
            );
        }
    }

    #[test]
    fn an_answer_to_initialize_that_cannot_be_read_stops_the_adapter() {
        for answer in [
            r#"{"jsonrpc":"2.0","id":0,"error":{"code":-32601,"message":"no"}}"#,
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}"#,
            r#"{"jsonrpc":"2.0","id":0,"result":"hello"}"#,
        ] {
            assert_eq!(
                first_event_after(answer),
                stopped(StopReason::InvalidManifest)
            );
        }
    }

    #[test]
    fn a_line_the_host_cannot_read_is_skipped_and_the_next_one_is_read() {
        for line in [
            "not json",
            r#"{"jsonrpc":"2.0","id":0,"method":"session/later","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":4,"result":{}}"#,
        ] {
            assert!(is_confirmed(&events_after(line)));
        }
    }

    #[test]
    fn an_adapter_that_talks_faster_than_its_pace_is_read_at_its_pace() {
        let host = StdioAdapterHost {
            burst_of_messages: 11,
            messages_per_second: 50,
            ..host()
        };
        let began = Instant::now();
        let events = start(
            &host,
            FIRST,
            &script(TALKATIVE_ADAPTER, &[MANIFEST, COMPLETED]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        for _ in 0..60 {
            assert!(is_confirmed(&events));
        }

        assert!(began.elapsed() >= Duration::from_millis(900));
    }

    #[test]
    fn an_adapter_that_leaves_too_much_unread_is_stopped_and_says_so() {
        let host = StdioAdapterHost {
            most_unwritten_bytes: 1 << 16,
            ..host()
        };
        let events = start(&host, FIRST, &script(ASKING_DEAF_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));
        let raised: Vec<RequestIdentifier> = (0..40).map(|_| raised_request(&events)).collect();

        let long_option = OptionIdentifier("x".repeat(10_000));
        for request_identifier in &raised {
            host.answer(request_identifier, &Outcome::Selected(long_option.clone()));
        }

        let stop = loop {
            match events.recv_timeout(PATIENCE) {
                Ok(Event::RequestWithdrawn(_)) => {}
                other => break other,
            }
        };
        host.shut_down();
        assert_eq!(stop, Ok(stopped(StopReason::StoppedReading)));
    }

    #[test]
    fn an_adapter_that_leaves_its_refusals_unread_is_stopped_and_says_so() {
        let host = StdioAdapterHost {
            most_unwritten_bytes: 1 << 10,
            burst_of_messages: 10_000,
            ..host()
        };
        let events = start(&host, FIRST, &script(UNASKABLE_DEAF_ADAPTER, &[MANIFEST]));
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));

        let stop = events.recv_timeout(PATIENCE);
        host.shut_down();

        assert_eq!(stop, Ok(stopped(StopReason::StoppedReading)));
    }

    #[test]
    fn a_line_that_is_not_utf8_is_skipped_and_the_next_one_is_read() {
        let events = start(&host(), FIRST, &script(UNREADABLE_ADAPTER, &[COMPLETED]));

        assert!(is_confirmed(&events));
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

        let events = start(&host, FIRST, &command("adapter", &[]));

        assert!(is_confirmed(&events));
    }

    #[cfg(unix)]
    #[test]
    fn a_command_with_a_slash_is_a_path_from_the_folder_of_the_host() {
        let folder = TemporaryFolder::new("folder");
        std::fs::create_dir_all(folder.0.join("scripts")).unwrap();
        write_script(&folder.0.join("scripts/adapter"), NEIGHBORLY_ADAPTER, 0o755);
        let host = StdioAdapterHost::new(folder.0.clone(), no_packages());

        let events = start(&host, FIRST, &command("scripts/adapter", &[]));

        assert!(matches!(
            events.recv_timeout(PATIENCE),
            Ok(Event::SessionUpdated { .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn a_launch_that_fails_says_whether_the_command_was_found() {
        let folder = TemporaryFolder::new("refused");
        write_script(&folder.0.join("adapter"), NEIGHBORLY_ADAPTER, 0o644);
        let host = StdioAdapterHost {
            search_path: SearchPath::new(Some("/usr/bin:/bin".into()), None),
            ..StdioAdapterHost::new(folder.0.clone(), no_packages())
        };
        let launch = |program| {
            host.launch(
                FIRST,
                &adapter_identifier(),
                &AdapterSource::Command(command(program, &[])),
                &PackageTrust::default(),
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

    #[cfg(unix)]
    #[test]
    fn a_package_runs_its_entry_with_the_runtime_and_the_arguments_of_the_configuration() {
        let folder = TemporaryFolder::new("packaged");
        let application = folder.0.join("Blossom.app");
        let helpers = application.join("Contents/Helpers");
        std::fs::create_dir_all(&helpers).unwrap();
        write_script(&helpers.join("bun"), PACKAGE_RUNTIME, 0o755);
        write_package(
            &application.join("Contents/Resources/adapters/claude"),
            "claude",
            "0.1.0",
            PACKAGED_ADAPTER.as_bytes(),
        );
        let host = StdioAdapterHost::new(
            folder.0.clone(),
            Arc::new(PackageFolders::new(&application, &folder.0)),
        );
        let package = |identifier: &str| AdapterSource::Package {
            identifier: PackageIdentifier(identifier.to_owned()),
            arguments: vec!["you/app".to_owned()],
        };

        let events = launch_source(&host, FIRST, &package("claude"));

        assert!(is_confirmed(&events));
        assert_eq!(
            host.launch(
                FIRST,
                &adapter_identifier(),
                &package("codex"),
                &PackageTrust::default(),
                Arc::new(|_| {})
            ),
            Err(StopReason::PackageNotFound)
        );
        let claude = PackageFolders::new(&application, &folder.0)
            .resolve(
                &PackageIdentifier("claude".to_owned()),
                &PackageTrust::default(),
            )
            .unwrap();
        let revoked = PackageTrust {
            installed: Vec::new(),
            revoked: vec![claude.digest],
        };
        assert_eq!(
            host.launch(
                FIRST,
                &adapter_identifier(),
                &package("claude"),
                &revoked,
                Arc::new(|_| {})
            ),
            Err(StopReason::Revoked)
        );
    }

    fn parent(child: &std::path::Path, exits_at_once: bool) -> AdapterCommand {
        let child = child.to_string_lossy();
        let exits_at_once = if exits_at_once { "yes" } else { "" };
        script(PARENT_ADAPTER, &[MANIFEST, &child, exits_at_once])
    }

    fn has_ended(child: &std::path::Path) -> bool {
        let began = Instant::now();
        let Some(identifier) = std::fs::read_to_string(child)
            .ok()
            .and_then(|text| text.parse::<libc::pid_t>().ok())
        else {
            return false;
        };
        while began.elapsed() < PATIENCE {
            if unsafe { libc::kill(identifier, 0) } != 0 {
                return true;
            }
            thread::sleep(Duration::from_millis(20));
        }
        false
    }

    fn host() -> StdioAdapterHost {
        StdioAdapterHost::new(PathBuf::from("."), no_packages())
    }

    fn no_packages() -> Arc<dyn AdapterPackages> {
        let nowhere = std::path::Path::new("/nonexistent");
        Arc::new(PackageFolders::new(nowhere, nowhere))
    }

    fn launch(
        host: &StdioAdapterHost,
        expected_answer: &str,
        extra_line: &str,
    ) -> (Receiver<Event>, [RequestIdentifier; 2]) {
        let events = start(
            host,
            FIRST,
            &script(FAKE_ADAPTER, &[expected_answer, extra_line, MANIFEST]),
        );
        assert_eq!(events.recv_timeout(PATIENCE), Ok(connected()));
        let raised = [raised_request(&events), raised_request(&events)];
        (events, raised)
    }

    fn start(
        host: &StdioAdapterHost,
        launch_number: LaunchNumber,
        command: &AdapterCommand,
    ) -> Receiver<Event> {
        launch_source(
            host,
            launch_number,
            &AdapterSource::Command(command.clone()),
        )
    }

    fn launch_source(
        host: &StdioAdapterHost,
        launch_number: LaunchNumber,
        source: &AdapterSource,
    ) -> Receiver<Event> {
        let (sender, events) = mpsc::channel();
        host.launch(
            launch_number,
            &adapter_identifier(),
            source,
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

    fn first_event_after(first_line: &str) -> Event {
        events_after(first_line).recv_timeout(PATIENCE).unwrap()
    }

    fn events_after(first_line: &str) -> Receiver<Event> {
        start(
            &host(),
            FIRST,
            &script(TWO_LINE_ADAPTER, &[first_line, COMPLETED]),
        )
    }

    #[cfg(unix)]
    fn write_script(path: &std::path::Path, script: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt;

        std::fs::write(path, script).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    fn script(script: &str, arguments: &[&str]) -> AdapterCommand {
        let words: Vec<&str> = ["-c", script, "adapter"]
            .iter()
            .chain(arguments)
            .copied()
            .collect();
        command("sh", &words)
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

    fn answered(action_identifier: u64, answer: ActionAnswer) -> Event {
        Event::ActionAnswered {
            action_identifier: ActionIdentifier(action_identifier),
            answer,
        }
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
