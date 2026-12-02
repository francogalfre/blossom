use crate::cost::Cost;
use crate::tokens::Tokens;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rates {
    pub input: u64,
    pub output: u64,
    pub cache_read: Option<u64>,
    pub cache_written_short: Option<u64>,
    pub cache_written_long: Option<u64>,
}

impl Rates {
    pub(crate) fn cost(self, tokens: Tokens) -> Cost {
        let mut cost = Cost::priced(tokens.input, self.input);
        cost.add(Cost::priced(tokens.output, self.output));
        cost.add(rated(tokens.cache_read, self.cache_read));
        cost.add(rated(tokens.cache_written_short, self.cache_written_short));
        cost.add(rated(tokens.cache_written_long, self.cache_written_long));
        let unsorted = tokens.cache_written_unsorted();
        cost.add(match unsorted {
            0 => Cost::default(),
            _ => rated(unsorted, self.cache_written_short).at_least(),
        });
        cost
    }

    pub(crate) fn saved(self, tokens: Tokens) -> Cost {
        match self.cache_read {
            Some(cache_read) => {
                Cost::priced(tokens.cache_read, self.input.saturating_sub(cache_read))
            }
            None => Cost::default(),
        }
    }
}

fn rated(tokens: u64, rate: Option<u64>) -> Cost {
    match (tokens, rate) {
        (0, _) => Cost::default(),
        (_, Some(rate)) => Cost::priced(tokens, rate),
        (_, None) => Cost::unpriced(tokens),
    }
}
