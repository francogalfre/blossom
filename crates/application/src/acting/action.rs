use super::{ActionIdentifier, ActionRequest};
use crate::adapter::AdapterIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub identifier: ActionIdentifier,
    pub adapter_identifier: AdapterIdentifier,
    pub generation: u64,
    pub request: ActionRequest,
}
