use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const LONGEST_OUTPUT: u64 = 64 * 1024;
const POLL: Duration = Duration::from_millis(20);

pub(crate) fn output(command: &mut Command, patience: Duration) -> Option<String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut output = String::new();
        let _ = stdout.take(LONGEST_OUTPUT).read_to_string(&mut output);
        output
    });
    let started = Instant::now();
    let has_ended = loop {
        match child.try_wait() {
            Ok(Some(_)) => break true,
            Ok(None) if started.elapsed() < patience => thread::sleep(POLL),
            _ => break false,
        }
    };
    if !has_ended {
        if let Ok(group) = libc::pid_t::try_from(child.id()) {
            unsafe {
                libc::kill(-group, libc::SIGKILL);
            }
        }
        let _ = child.wait();
        return None;
    }
    reader.join().ok()
}
