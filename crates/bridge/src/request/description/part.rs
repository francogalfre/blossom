use blossom_domain::request;

use super::kind::PartKind;

#[derive(uniffi::Record)]
pub struct DescriptionPart {
    pub text: String,
    pub kind: PartKind,
}

impl From<request::DescriptionPart> for DescriptionPart {
    fn from(part: request::DescriptionPart) -> Self {
        Self {
            text: part.text,
            kind: part.kind.into(),
        }
    }
}
