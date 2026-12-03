use std::collections::BTreeSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Situation {
    pub contract_version: u32,
    pub is_alerting: bool,
    pub kept: String,
    pub links: BTreeSet<String>,
}
