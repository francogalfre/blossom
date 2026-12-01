use blossom_domain::address::WebAddress;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub label: String,
    pub address: WebAddress,
}
