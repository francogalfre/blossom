use blossom_domain::request;

#[derive(uniffi::Record)]
pub struct QuestionOption {
    pub identifier: String,
    pub name: String,
}

impl From<request::QuestionOption> for QuestionOption {
    fn from(option: request::QuestionOption) -> Self {
        Self {
            identifier: option.identifier.0,
            name: option.name,
        }
    }
}
