mod kind;
mod part;

use blossom_domain::request;
use part::DescriptionPart;

#[derive(uniffi::Record)]
pub struct RequestDescription {
    pub parts: Vec<DescriptionPart>,
    pub is_cut: bool,
    pub has_marks: bool,
}

impl From<&request::Description> for RequestDescription {
    fn from(description: &request::Description) -> Self {
        Self {
            parts: description
                .parts()
                .iter()
                .cloned()
                .map(DescriptionPart::from)
                .collect(),
            is_cut: description.is_cut(),
            has_marks: description.has_marks(),
        }
    }
}
