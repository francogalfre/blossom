use crate::rates::Rates;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Longer {
    pub prompt_above: u64,
    pub rates: Option<Rates>,
}
