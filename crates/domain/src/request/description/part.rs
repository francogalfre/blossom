use super::PartKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescriptionPart {
    pub text: String,
    pub kind: PartKind,
}
