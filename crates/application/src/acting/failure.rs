use super::{ActionRequest, Refusal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActingFailure {
    pub request: ActionRequest,
    pub refusal: Refusal,
}
