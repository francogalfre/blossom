#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SpanStyle {
    pub is_strong: bool,
    pub is_emphasis: bool,
    pub is_code: bool,
    pub is_struck: bool,
    pub is_link: bool,
}
