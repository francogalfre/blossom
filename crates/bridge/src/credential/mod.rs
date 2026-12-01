mod keeper;

use std::sync::{Arc, Mutex, PoisonError};

use blossom_application::plugin::{PluginIdentifier, Secret};
use blossom_application::ports::CredentialStore;
pub use keeper::CredentialKeeper;

#[derive(Default)]
pub struct KeeperSlot {
    keeper: Mutex<Option<Arc<dyn CredentialKeeper>>>,
}

impl KeeperSlot {
    pub fn hold(&self, keeper: Arc<dyn CredentialKeeper>) {
        *self.keeper.lock().unwrap_or_else(PoisonError::into_inner) = Some(keeper);
    }

    fn keeper(&self) -> Option<Arc<dyn CredentialKeeper>> {
        self.keeper
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl CredentialStore for KeeperSlot {
    fn read(&self, plugin: &PluginIdentifier, host: &str) -> Option<Secret> {
        Secret::new(self.keeper()?.read(account(plugin, host))?)
    }

    fn write(&self, plugin: &PluginIdentifier, host: &str, secret: &Secret) -> bool {
        self.keeper()
            .is_some_and(|keeper| keeper.write(account(plugin, host), secret.exposed().to_owned()))
    }

    fn delete(&self, plugin: &PluginIdentifier, host: &str) {
        if let Some(keeper) = self.keeper() {
            keeper.delete(account(plugin, host));
        }
    }
}

fn account(plugin: &PluginIdentifier, host: &str) -> String {
    format!("{} {host}", plugin.0)
}
