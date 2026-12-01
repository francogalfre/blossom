use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Page {
    pub(crate) status: PageStatus,
}

#[derive(Deserialize)]
pub(crate) struct PageStatus {
    pub(crate) indicator: String,
}
