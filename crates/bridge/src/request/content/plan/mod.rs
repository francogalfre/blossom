mod kind;
mod marker;
mod span;

use blossom_domain::request;
use kind::PlanBlockKind;

#[derive(uniffi::Record)]
pub struct PlanBlock {
    pub kind: PlanBlockKind,
    pub is_quoted: bool,
}

impl From<request::PlanBlock> for PlanBlock {
    fn from(block: request::PlanBlock) -> Self {
        Self {
            kind: block.kind.into(),
            is_quoted: block.is_quoted,
        }
    }
}
