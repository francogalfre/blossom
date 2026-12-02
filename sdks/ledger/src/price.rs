use crate::longer::Longer;
use crate::rates::Rates;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price {
    pub model: &'static str,
    pub rates: Rates,
    pub longer: Option<Longer>,
}

impl Price {
    pub(crate) fn names(&self, model: &str) -> bool {
        match model.strip_prefix(self.model) {
            Some("") => true,
            Some(rest) => rest.strip_prefix('-').is_some_and(is_a_snapshot_date),
            None => false,
        }
    }

    pub(crate) fn rates_for(&self, prompt: u64) -> Option<Rates> {
        match self.longer {
            Some(longer) if prompt > longer.prompt_above => longer.rates,
            _ => Some(self.rates),
        }
    }
}

fn is_a_snapshot_date(text: &str) -> bool {
    let digits = |part: &str, length: usize| {
        part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    match text.split('-').collect::<Vec<_>>().as_slice() {
        [compact] => digits(compact, 8),
        [year, month, day] => digits(year, 4) && digits(month, 2) && digits(day, 2),
        _ => false,
    }
}
