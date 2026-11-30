use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct ConfigurationDocument {
    pub adapters: Vec<AdapterDocument>,
}

#[derive(Deserialize)]
pub(super) struct AdapterDocument {
    pub command: String,
    #[serde(default)]
    pub arguments: Vec<String>,
}
