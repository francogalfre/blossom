mod available;
pub(crate) mod changes;
mod fault;
mod hooks;
mod included;
mod installation;
mod intent;
mod report;
mod repositories;
mod state;
mod task;
mod work;

#[cfg(test)]
mod tests;

pub use available::AvailableAdapter;
pub use fault::HooksFault;
pub use hooks::Hooks;
pub use included::IncludedAdapter;
pub use installation::Installation;
pub use intent::ConnectionIntent;
pub use report::ConnectionReport;
pub use repositories::{RepositoriesFault, RepositoryListing};
pub use state::{AgentConnection, ConnectionState};
pub use task::{ConnectionTask, connection_tasks};
pub use work::Work;
