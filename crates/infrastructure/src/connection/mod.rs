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
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_application::connection::{
    ConnectionReport, ConnectionTask, Hooks, HooksFault, IncludedAdapter, Installation,
    RepositoriesFault,
};
use blossom_application::event::Event;
use blossom_application::ports::{AdapterPackages, Connections, EventSink};

use backup::Backups;
use finder::Finder;
use hooks::{Template, inspect, installed, removed};
use location::Location;

const SHELL_PATIENCE: Duration = Duration::from_secs(3);
const GITHUB_PATIENCE: Duration = Duration::from_secs(30);

pub struct HookConnections {
    home: PathBuf,
    shell: PathBuf,
    packages: Arc<dyn AdapterPackages>,
    tasks: Mutex<Option<Sender<ConnectionTask>>>,
}

impl HookConnections {
    pub fn new(home: PathBuf, shell: PathBuf, packages: Arc<dyn AdapterPackages>) -> Self {
        Self {
            home,
            shell,
            packages,
            tasks: Mutex::new(None),
        }
    }
}

impl Connections for HookConnections {
    fn start(&self, sink: EventSink) {
        let (sender, receiver) = mpsc::channel::<ConnectionTask>();
        *self.tasks.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
        let worker = Worker {
            home: self.home.clone(),
            packages: Arc::clone(&self.packages),
            finder: None,
            shell: self.shell.clone(),
        };
        thread::spawn(move || {
            let mut worker = worker;
            sink(worker.inspected());
            for task in receiver {
                sink(worker.perform(task));
            }
        });
    }

    fn perform(&self, task: ConnectionTask) {
        if let Some(sender) = self
            .tasks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = sender.send(task);
        }
    }
}

struct Worker {
    home: PathBuf,
    shell: PathBuf,
    packages: Arc<dyn AdapterPackages>,
    finder: Option<Finder>,
}

impl Worker {
    fn perform(&mut self, task: ConnectionTask) -> Vec<Event> {
        let report = match task {
            ConnectionTask::Inspect => return self.inspected(),
            ConnectionTask::Connect { adapter, arguments } => self.connect(adapter, arguments),
            ConnectionTask::Disconnect(adapter) => ConnectionReport::Disconnected {
                adapter,
                hooks: self.disconnect(adapter),
            },
            ConnectionTask::ListRepositories => ConnectionReport::Listed(self.repositories()),
        };
        vec![Event::ConnectionReported(report)]
    }

    fn inspected(&mut self) -> Vec<Event> {
        IncludedAdapter::ALL
            .into_iter()
            .map(|adapter| {
                Event::ConnectionReported(ConnectionReport::Inspected {
                    adapter,
                    installation: if self.finder().find(&Location::of(adapter)).is_some() {
                        Installation::Found
                    } else {
                        Installation::Missing
                    },
                    hooks: self.hooks(adapter),
                })
            })
            .collect()
    }

    fn hooks(&self, adapter: IncludedAdapter) -> Hooks {
        let Some(location) = Location::of(adapter).hooks else {
            return Hooks::NotNeeded;
        };
        let layout = location.layout(adapter);
        let Some(template) = self.template(adapter, &layout) else {
            return Hooks::LeftAlone(HooksFault::MissingTemplate);
        };
        match file::read(&location.path(&self.home)) {
            Ok(contents) => inspect(contents.text(), &template, &layout),
            Err(fault) => Hooks::LeftAlone(fault),
        }
    }

    fn connect(&mut self, adapter: IncludedAdapter, arguments: Vec<String>) -> ConnectionReport {
        let Some(package) = self.packages.package(adapter) else {
            return ConnectionReport::NotConnected {
                adapter,
                hooks: Hooks::LeftAlone(HooksFault::MissingTemplate),
            };
        };
        let hooks = match Location::of(adapter).hooks {
            None => Ok(Hooks::NotNeeded),
            Some(location) => {
                let layout = location.layout(adapter);
                let path = location.path(&self.home);
                match self.template(adapter, &layout) {
                    None => Err(HooksFault::MissingTemplate),
                    Some(template) => file::read(&path).and_then(|contents| {
                        if let Some(text) = installed(contents.text(), &template, &layout)? {
                            file::write(
                                &path,
                                &contents,
                                &text,
                                &Backups::of(&self.home, adapter.name()),
                            )?;
                        }
                        Ok(Hooks::Complete)
                    }),
                }
            }
        };
        match hooks {
            Ok(hooks) => {
                let mut command = package.command;
                command.arguments.extend(arguments);
                ConnectionReport::Connected {
                    adapter,
                    command,
                    hooks,
                }
            }
            Err(fault) => ConnectionReport::NotConnected {
                adapter,
                hooks: Hooks::LeftAlone(fault),
            },
        }
    }

    fn disconnect(&self, adapter: IncludedAdapter) -> Hooks {
        let Some(location) = Location::of(adapter).hooks else {
            return Hooks::NotNeeded;
        };
        let layout = location.layout(adapter);
        let path = location.path(&self.home);
        let outcome = file::read(&path).and_then(|contents| {
            if let Some(text) = removed(contents.text(), &layout)? {
                file::write(
                    &path,
                    &contents,
                    &text,
                    &Backups::of(&self.home, adapter.name()),
                )?;
            }
            Ok(())
        });
        match outcome {
            Ok(()) => Hooks::Absent,
            Err(fault) => Hooks::LeftAlone(fault),
        }
    }

    fn repositories(&mut self) -> Result<Vec<String>, RepositoriesFault> {
        let program = self
            .finder()
            .find(&Location::of(IncludedAdapter::Actions))
            .ok_or(RepositoriesFault::Failed)?;
        github::repositories(&program, &self.home, GITHUB_PATIENCE)
    }

    fn template(&self, adapter: IncludedAdapter, layout: &hooks::Layout) -> Option<Template> {
        let path = self.packages.package(adapter)?.hooks?;
        Template::read(&fs::read_to_string(path).ok()?, layout)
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
