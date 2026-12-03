mod backup;
mod file;
mod finder;
mod github;
mod hooks;
mod location;
mod removal;
mod shell;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_application::connection::{
    ConnectionReport, ConnectionTask, Hooks, HooksFault, IncludedAdapter, Installation,
    RepositoriesFault,
};
use blossom_application::event::Event;
use blossom_application::package::{PackageIdentifier, PackageTrust, ResolvedPackage};
use blossom_application::ports::{AdapterPackages, Connections, EventSink};

use crate::catalog::digest;

use backup::Backups;
use finder::Finder;
use hooks::{Layout, Template, inspect, installed};
use location::Location;

pub use removal::{HooksRemoval, blossom_hooks, take_out_blossom_hooks};

pub const SHARED_FOLDER: &str = "Library/Application Support/Blossom";
pub const BACKUPS: &str = "backups";
const SHELL_PATIENCE: Duration = Duration::from_secs(3);
const GITHUB_PATIENCE: Duration = Duration::from_secs(30);

pub struct HookConnections {
    home: PathBuf,
    shell: PathBuf,
    packages: Arc<dyn AdapterPackages>,
    tasks: Sender<ConnectionTask>,
    waiting: Mutex<Option<Receiver<ConnectionTask>>>,
}

impl HookConnections {
    pub fn new(home: PathBuf, shell: PathBuf, packages: Arc<dyn AdapterPackages>) -> Self {
        let (tasks, waiting) = mpsc::channel();
        Self {
            home,
            shell,
            packages,
            tasks,
            waiting: Mutex::new(Some(waiting)),
        }
    }
}

impl Connections for HookConnections {
    fn start(&self, sink: EventSink) {
        let Some(receiver) = self
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return;
        };
        let worker = Worker {
            home: self.home.clone(),
            packages: Arc::clone(&self.packages),
            finder: None,
            shell: self.shell.clone(),
        };
        thread::spawn(move || {
            let mut worker = worker;
            sink(worker.inspected(&PackageTrust::default()));
            for task in receiver {
                sink(worker.perform(task));
            }
        });
    }

    fn perform(&self, task: ConnectionTask) {
        let _ = self.tasks.send(task);
    }
}

struct Worker {
    home: PathBuf,
    shell: PathBuf,
    packages: Arc<dyn AdapterPackages>,
    finder: Option<Finder>,
}

struct HooksFile {
    template: Template,
    layout: Layout,
    path: PathBuf,
    switch: Option<&'static str>,
}

impl HooksFile {
    fn connect(&self, home: &Path, name: &str) -> Result<(), HooksFault> {
        let contents = file::read(&self.path, self.layout.format)?;
        if self.is_turned_off(contents.text()) {
            return Err(HooksFault::TurnedOff);
        }
        if let Some(text) = installed(contents.text(), &self.template, &self.layout)? {
            file::write(
                &self.path,
                &contents,
                &text,
                &Backups::of(home, name, self.layout.format.extension()),
            )?;
        }
        Ok(())
    }

    fn disconnect(&self, home: &Path, name: &str) -> Result<(), HooksFault> {
        removal::take_out(home, name, &self.path, &self.layout, Some(&self.template))
    }

    fn inspect(&self, text: &str) -> Hooks {
        if self.is_turned_off(text) {
            Hooks::LeftAlone(HooksFault::TurnedOff)
        } else {
            inspect(text, &self.template, &self.layout)
        }
    }

    fn is_turned_off(&self, text: &str) -> bool {
        self.switch.is_some_and(|pointer| {
            serde_json::from_str::<serde_json::Value>(text)
                .is_ok_and(|root| root.pointer(pointer) == Some(&serde_json::Value::Bool(true)))
        })
    }
}

impl Worker {
    fn perform(&mut self, task: ConnectionTask) -> Vec<Event> {
        let report = match task {
            ConnectionTask::Inspect(trust) => return self.inspected(&trust),
            ConnectionTask::Connect { adapter, trust, .. } => self.connect(adapter, &trust),
            ConnectionTask::Disconnect { adapter, trust } => ConnectionReport::Disconnected {
                adapter,
                hooks: self.disconnect(adapter, &trust),
            },
            ConnectionTask::ListRepositories(trust) => {
                ConnectionReport::Listed(self.repositories(&trust))
            }
        };
        vec![Event::ConnectionReported(report)]
    }

    fn inspected(&mut self, trust: &PackageTrust) -> Vec<Event> {
        IncludedAdapter::ALL
            .into_iter()
            .map(|adapter| {
                Event::ConnectionReported(ConnectionReport::Inspected {
                    adapter,
                    installation: if self.find(adapter, trust).is_some() {
                        Installation::Found
                    } else {
                        Installation::Missing
                    },
                    hooks: self.hooks(adapter, trust),
                })
            })
            .collect()
    }

    fn hooks(&self, adapter: IncludedAdapter, trust: &PackageTrust) -> Hooks {
        match self.hooks_file(adapter, self.running(adapter, trust)) {
            Ok(None) => Hooks::NotNeeded,
            Ok(Some(hooks)) => match file::read(&hooks.path, hooks.layout.format) {
                Ok(contents) => hooks.inspect(contents.text()),
                Err(fault) => Hooks::LeftAlone(fault),
            },
            Err(fault) => Hooks::LeftAlone(fault),
        }
    }

    fn connect(&self, adapter: IncludedAdapter, trust: &PackageTrust) -> ConnectionReport {
        let package = self.running(adapter, trust);
        let outcome = self.hooks_file(adapter, package).and_then(|hooks| {
            let Some(hooks) = hooks else {
                return Ok(Hooks::NotNeeded);
            };
            hooks.connect(&self.home, adapter.name())?;
            Ok(Hooks::Complete)
        });
        match outcome {
            Ok(hooks) => ConnectionReport::Connected { adapter, hooks },
            Err(fault) => ConnectionReport::NotConnected {
                adapter,
                hooks: Hooks::LeftAlone(fault),
            },
        }
    }

    fn disconnect(&self, adapter: IncludedAdapter, trust: &PackageTrust) -> Hooks {
        let package = self.packages.resolve(&identifier(adapter), trust);
        let outcome = self.hooks_file(adapter, package).and_then(|hooks| {
            let Some(hooks) = hooks else {
                return Ok(Hooks::NotNeeded);
            };
            hooks.disconnect(&self.home, adapter.name())?;
            Ok(Hooks::Absent)
        });
        outcome.unwrap_or_else(Hooks::LeftAlone)
    }

    fn repositories(&mut self, trust: &PackageTrust) -> Result<Vec<String>, RepositoriesFault> {
        let program = self
            .find(IncludedAdapter::Actions, trust)
            .ok_or(RepositoriesFault::Failed)?;
        github::repositories(&program, &self.home, GITHUB_PATIENCE)
    }

    fn hooks_file(
        &self,
        adapter: IncludedAdapter,
        package: Option<ResolvedPackage>,
    ) -> Result<Option<HooksFile>, HooksFault> {
        let package = package.ok_or(HooksFault::MissingTemplate)?;
        let location = Location::of(adapter);
        let hook = match (package.hooks.as_slice(), location.target) {
            ([], None) => return Ok(None),
            ([hook], Some(target)) if hook.target == Path::new(target) => hook,
            _ => return Err(HooksFault::MissingTemplate),
        };
        let layout = location
            .layout(adapter)
            .ok_or(HooksFault::MissingTemplate)?;
        let template = fs::read(&hook.path)
            .ok()
            .filter(|bytes| digest(bytes) == hook.digest)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .and_then(|text| Template::read(&text, &layout))
            .ok_or(HooksFault::MissingTemplate)?;
        Ok(Some(HooksFile {
            template,
            layout,
            path: self.home.join(&hook.target),
            switch: location.switch,
        }))
    }

    fn running(&self, adapter: IncludedAdapter, trust: &PackageTrust) -> Option<ResolvedPackage> {
        self.packages
            .resolve(&identifier(adapter), trust)
            .filter(|package| !trust.is_revoked(package))
    }

    fn find(&mut self, adapter: IncludedAdapter, trust: &PackageTrust) -> Option<PathBuf> {
        let program = self.running(adapter, trust)?.tool.program;
        let folders = Location::of(adapter).folders;
        self.finder().find(&program, folders)
    }

    fn finder(&mut self) -> &Finder {
        self.finder.get_or_insert_with(|| {
            Finder::new(
                &self.home,
                shell::login_path(&self.shell, &self.home, SHELL_PATIENCE),
            )
        })
    }
}

fn identifier(adapter: IncludedAdapter) -> PackageIdentifier {
    PackageIdentifier(adapter.name().to_owned())
}
