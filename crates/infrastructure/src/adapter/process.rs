use std::io::{self, ErrorKind};
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Instant;

use super::connection::Connection;
use super::introduction::Introduction;

pub(super) struct AdapterProcess {
    pub connection: Arc<Connection>,
    identifier: libc::pid_t,
    is_ending: AtomicBool,
    introduction: Mutex<Introduction>,
    has_exited: Mutex<bool>,
    exit: Condvar,
}

impl AdapterProcess {
    pub(super) fn start(connection: Arc<Connection>, mut child: Child) -> Option<Arc<Self>> {
        let Ok(identifier) = libc::pid_t::try_from(child.id()) else {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        };
        let process = Arc::new(Self {
            connection,
            identifier,
            is_ending: AtomicBool::new(false),
            introduction: Mutex::new(Introduction::Awaited),
            has_exited: Mutex::new(false),
            exit: Condvar::new(),
        });
        let watched = Arc::clone(&process);
        thread::spawn(move || watched.watch(child));
        Some(process)
    }

    pub(super) fn begins_to_end(&self) -> bool {
        !self.is_ending.swap(true, Ordering::Relaxed)
    }

    pub(super) fn end(&self) {
        let has_exited = lock(&self.has_exited);
        if !*has_exited {
            self.kill_with_its_group();
        }
    }

    pub(super) fn end_by(&self, deadline: Instant) {
        let has_exited = self.wait_for_exit(deadline);
        if !*has_exited {
            self.kill_with_its_group();
        }
    }

    pub(super) fn end_unless_introduced_by(&self, deadline: Instant) {
        let has_exited = self.wait_for_exit(deadline);
        let mut introduction = lock(&self.introduction);
        if !*has_exited && *introduction == Introduction::Awaited {
            *introduction = Introduction::Overdue;
            self.kill_with_its_group();
        }
    }

    pub(super) fn receive_introduction(&self) {
        let mut introduction = lock(&self.introduction);
        if *introduction == Introduction::Awaited {
            *introduction = Introduction::Received;
        }
    }

    pub(super) fn is_introduction_overdue(&self) -> bool {
        *lock(&self.introduction) == Introduction::Overdue
    }

    fn wait_for_exit(&self, deadline: Instant) -> MutexGuard<'_, bool> {
        let patience = deadline.saturating_duration_since(Instant::now());
        let (has_exited, _) = self
            .exit
            .wait_timeout_while(lock(&self.has_exited), patience, |has_exited| !*has_exited)
            .unwrap_or_else(PoisonError::into_inner);
        has_exited
    }

    fn watch(&self, mut child: Child) {
        let has_left_its_group = self.has_exited_without_being_reaped();
        let mut has_exited = lock(&self.has_exited);
        if has_left_its_group {
            self.kill_with_its_group();
        }
        let _ = child.wait();
        *has_exited = true;
        self.exit.notify_all();
    }

    fn has_exited_without_being_reaped(&self) -> bool {
        let Ok(identifier) = libc::id_t::try_from(self.identifier) else {
            return false;
        };
        loop {
            let mut information = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
            let result = unsafe {
                libc::waitid(
                    libc::P_PID,
                    identifier,
                    information.as_mut_ptr(),
                    libc::WEXITED | libc::WNOWAIT,
                )
            };
            if result == 0 {
                return true;
            }
            if io::Error::last_os_error().kind() != ErrorKind::Interrupted {
                return false;
            }
        }
    }

    fn kill_with_its_group(&self) {
        unsafe {
            libc::kill(self.identifier, libc::SIGKILL);
            libc::killpg(self.identifier, libc::SIGKILL);
        }
    }
}

fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
