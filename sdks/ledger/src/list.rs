use crate::cost::Cost;
use crate::price::Price;
use crate::tokens::Tokens;

#[derive(Debug)]
pub struct PriceList {
    pub provider: &'static str,
    pub updated: &'static str,
    pub prices: &'static [Price],
}

impl PriceList {
    pub fn find(&self, model: &str) -> Option<&Price> {
        let model = model.to_ascii_lowercase();
        let model = model.rsplit('/').next().unwrap_or_default();
        self.prices.iter().find(|price| price.names(model))
    }

    pub(crate) fn cost(&self, model: Option<&str>, tokens: Tokens, prompt: u64) -> (Cost, Cost) {
        match model
            .and_then(|model| self.find(model))
            .and_then(|price| price.rates_for(prompt))
        {
            Some(rates) => (rates.cost(tokens), rates.saved(tokens)),
            None => (Cost::unpriced(tokens.total()), Cost::default()),
        }
    }
}
