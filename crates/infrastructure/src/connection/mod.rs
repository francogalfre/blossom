mod backup;
mod file;
mod finder;
mod github;
mod hooks;
mod location;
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
use hooks::{Layout, Template, inspect, installed, removed};
use location::Location;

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
            Ok(Some(hooks)) => match file::read(&hooks.path) {
                Ok(contents) => inspect(contents.text(), &hooks.template, &hooks.layout),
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
            let contents = file::read(&hooks.path)?;
            if let Some(text) = installed(contents.text(), &hooks.template, &hooks.layout)? {
                file::write(
                    &hooks.path,
                    &contents,
                    &text,
                    &Backups::of(&self.home, adapter.name()),
                )?;
            }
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
            let contents = file::read(&hooks.path)?;
            if let Some(text) = removed(contents.text(), &hooks.layout)? {
                file::write(
                    &hooks.path,
                    &contents,
                    &text,
                    &Backups::of(&self.home, adapter.name()),
                )?;
            }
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
        let layout = location.layout(adapter);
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
