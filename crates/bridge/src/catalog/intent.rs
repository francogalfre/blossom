use blossom_application::catalog;
use blossom_application::package::PackageIdentifier;
use blossom_application::plugin::PluginIdentifier;

#[derive(uniffi::Enum)]
pub enum CatalogIntent {
    Browse,
    Add { plugin_identifier: String },
    Install { package_identifier: String },
}

impl From<CatalogIntent> for catalog::CatalogIntent {
    fn from(intent: CatalogIntent) -> Self {
        match intent {
            CatalogIntent::Browse => Self::Browse,
            CatalogIntent::Add { plugin_identifier } => {
                Self::Add(PluginIdentifier(plugin_identifier))
            }
            CatalogIntent::Install { package_identifier } => {
                Self::Install(PackageIdentifier(package_identifier))
            }
        }
    }
}
