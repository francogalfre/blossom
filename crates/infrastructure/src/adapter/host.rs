use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::thread;

use blossom_application::configuration::AdapterCommand;
use blossom_application::ports::{AdapterError, AdapterHost, EventSink};
use blossom_protocol::PROTOCOL_VERSION;
use blossom_protocol::envelope::{JsonRpcVersion, Request};
use blossom_protocol::initialize::InitializeParameters;
use blossom_protocol::message::{AdapterMessage, HostRequest};

use super::translation::translate;

const INITIALIZE_REQUEST_IDENTIFIER: u64 = 0;

pub struct StdioAdapterHost;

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
        let mut input = process.stdin.take().expect("stdin is piped");
        let output = process.stdout.take().expect("stdout is piped");

        send_initialize(&mut input).map_err(failure)?;

        thread::spawn(move || {
            forward_events(BufReader::new(output), &sink);
            drop(input);
            let _ = process.kill();
            let _ = process.wait();
        });
        Ok(())
    }
}

fn send_initialize(input: &mut impl Write) -> io::Result<()> {
    let request = Request {
        jsonrpc: JsonRpcVersion::Two,
        id: INITIALIZE_REQUEST_IDENTIFIER,
        call: HostRequest::Initialize(InitializeParameters {
            protocol_version: PROTOCOL_VERSION,
        }),
    };
    serde_json::to_writer(&mut *input, &request)?;
    input.write_all(b"\n")?;
    input.flush()
}

fn forward_events(output: impl BufRead, sink: &EventSink) {
    for line in output.lines() {
        let Ok(line) = line else { return };
        let Ok(message) = serde_json::from_str::<AdapterMessage>(&line) else {
            continue;
        };
        let Ok(events) = translate(message) else {
            return;
        };
        events.into_iter().for_each(|event| sink(event));
    }
}
