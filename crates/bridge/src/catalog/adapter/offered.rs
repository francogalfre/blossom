use blossom_application::catalog::CatalogAdapter;
use blossom_application::state::NotchState;

const REPOSITORY: &str = "https://github.com/galfrevn/blossom";

#[derive(uniffi::Record)]
pub struct OfferedAdapter {
    pub identifier: String,
    pub display_name: String,
    pub description: String,
    pub tool: String,
    pub version: String,
    pub hooks: Vec<String>,
    pub size: u64,
    pub has_passed: bool,
    pub readme: String,
    pub can_be_installed: bool,
}

impl OfferedAdapter {
    pub(super) fn of(adapter: &CatalogAdapter, commit: &str, state: &NotchState) -> Self {
        Self {
            identifier: adapter.identifier.0.clone(),
            display_name: adapter.display_name.clone(),
            description: adapter.description.clone(),
            tool: adapter.tool.display_name.clone(),
            version: adapter.version.to_string(),
            hooks: adapter
                .hooks
                .iter()
                .map(|hook| format!("~/{}", hook.target.display()))
                .collect(),
            size: adapter.size,
            has_passed: adapter.has_passed,
            readme: format!(
                "{REPOSITORY}/blob/{commit}/adapters/{}/README.md",
                adapter.identifier.0
            ),
            can_be_installed: state
                .catalog
                .can_install(adapter, &state.plugins, &state.packages),
        }
    }
}
