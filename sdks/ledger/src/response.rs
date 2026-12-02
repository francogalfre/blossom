use crate::tokens::Tokens;

#[derive(Clone, Copy, Debug)]
pub struct Response<'a> {
    pub seconds: i64,
    pub project: &'a str,
    pub model: Option<&'a str>,
    pub tokens: Tokens,
    pub prompt: u64,
}
