use blossom_domain::request;

#[derive(uniffi::Record)]
pub struct PlanSpan {
    pub text: String,
    pub is_strong: bool,
    pub is_emphasis: bool,
    pub is_code: bool,
    pub is_struck: bool,
    pub is_link: bool,
}

impl From<request::Span> for PlanSpan {
    fn from(span: request::Span) -> Self {
        Self {
            text: span.text,
            is_strong: span.style.is_strong,
            is_emphasis: span.style.is_emphasis,
            is_code: span.style.is_code,
            is_struck: span.style.is_struck,
            is_link: span.style.is_link,
        }
    }
}

pub fn spans_of(spans: Vec<request::Span>) -> Vec<PlanSpan> {
    spans.into_iter().map(PlanSpan::from).collect()
}
