use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_application::notch::Notch;
use blossom_infrastructure::adapter::StdioAdapterHost;
use blossom_infrastructure::catalog::{HttpsCatalog, KEYS, LOWEST_SEQUENCE};
use blossom_infrastructure::connection::HookConnections;
use blossom_infrastructure::package::{FolderPackages, PackageFolders};
use blossom_infrastructure::plugin::{ExtismPluginHost, KINDS, extension};
use blossom_infrastructure::storage::FileConfigurationStore;
use blossom_infrastructure::worktree::GitWorktrees;

use blossom_application::plugin::PluginIdentifier;

use crate::credential::{CredentialKeeper, KeeperSlot};
use crate::diagnostic::DiagnosticContext;
use crate::error::CoreError;
use crate::intent::Intent;
use crate::observer::StateObserver;
use crate::signal::Signal;
use crate::snapshot::Snapshot;
use crate::terminal::{ForeignTerminals, TerminalJumper};

const PLUGIN_FOLDER: &str = "plugins";
const CATALOG_ADDRESS: Option<&str> = Some("https://galfrevn.github.io/blossom/");
const CATALOG_VARIABLE: &str = "BLOSSOM_CATALOG";
const SHELL_VARIABLE: &str = "SHELL";
const DEFAULT_SHELL: &str = "/bin/zsh";

#[derive(uniffi::Object)]
pub struct Core {
    notch: Notch,
    credentials: Arc<KeeperSlot>,
}

#[uniffi::export]
impl Core {
    #[uniffi::constructor]
    pub fn start(
        configuration_path: String,
        application_path: String,
        home_path: String,
    ) -> Result<Arc<Self>, CoreError> {
        let home = PathBuf::from(home_path);
        let configuration_store = FileConfigurationStore::new(PathBuf::from(configuration_path));
        let packages = Arc::new(PackageFolders::new(
            Path::new(&application_path),
            &configuration_store.folder(),
        ));
        let adapter_host = StdioAdapterHost::new(
            configuration_store.folder(),
            Arc::clone(&packages) as Arc<_>,
        );
        let credentials = Arc::new(KeeperSlot::default());
        let plugin_host = ExtismPluginHost::new(
            configuration_store.folder().join(PLUGIN_FOLDER),
            std::env::home_dir(),
            Arc::clone(&credentials) as Arc<_>,
        );
        let catalog_address = std::env::var(CATALOG_VARIABLE)
            .ok()
            .or_else(|| CATALOG_ADDRESS.map(str::to_owned));
        let catalog_source = HttpsCatalog::new(catalog_address.as_deref(), &KEYS, LOWEST_SEQUENCE);
        let worktrees = GitWorktrees::new(home.clone());
        let connections = HookConnections::new(
            home,
            std::env::var_os(SHELL_VARIABLE)
                .map(PathBuf::from)
                .filter(|shell| shell.is_absolute())
                .unwrap_or_else(|| PathBuf::from(DEFAULT_SHELL)),
            packages,
        );
        let installer =
            FolderPackages::new(Path::new(&application_path), &configuration_store.folder());
        let notch = Notch::start(
            Arc::new(configuration_store),
            Arc::new(adapter_host),
            Arc::new(plugin_host),
            Arc::new(catalog_source),
            Arc::new(connections),
            Arc::new(installer),
            Arc::new(worktrees),
        )?;
        Ok(Arc::new(Self { notch, credentials }))
    }

    pub fn subscribe(&self, observer: Arc<dyn StateObserver>) {
        self.notch.subscribe(Box::new(move |notch_state| {
            observer.state_changed(Snapshot::from(notch_state));
        }));
    }

    pub fn send(&self, intent: Intent) {
        self.notch.send(intent.into());
    }

    pub fn keep_credentials_in(&self, keeper: Arc<dyn CredentialKeeper>) {
        self.credentials.hold(keeper);
    }

    pub fn jump_with(&self, jumper: Arc<dyn TerminalJumper>) {
        self.notch.jump_with(Arc::new(ForeignTerminals(jumper)));
    }

    pub fn keep_credential(&self, plugin_identifier: String, host: String, secret: String) {
        self.notch
            .keep_credential(PluginIdentifier(plugin_identifier), host, secret);
    }

    pub fn plugin_file_extensions(&self) -> Vec<String> {
        KINDS.map(|kind| extension(kind).to_owned()).to_vec()
    }

    pub fn report(&self, signal: Signal) {
        self.notch.report(signal.into());
    }

    pub fn diagnostic(&self, context: DiagnosticContext) -> String {
        self.notch.diagnostic(&context.into())
    }

    pub fn shut_down(&self) {
        self.notch.shut_down();
    }
}
