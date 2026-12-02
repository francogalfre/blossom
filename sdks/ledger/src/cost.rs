const UNITS_IN_A_CENT: u128 = 10_000_000_000;
const CENTS_IN_A_DOLLAR: u128 = 100;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cost {
    units: u128,
    unpriced: u64,
    is_lower_bound: bool,
}

impl Cost {
    pub(crate) fn priced(tokens: u64, micro_dollars_a_million: u64) -> Self {
        Self {
            units: u128::from(tokens) * u128::from(micro_dollars_a_million),
            ..Self::default()
        }
    }

    pub(crate) fn unpriced(tokens: u64) -> Self {
        Self {
            unpriced: tokens,
            is_lower_bound: tokens > 0,
            ..Self::default()
        }
    }

    pub(crate) fn at_least(self) -> Self {
        Self {
            is_lower_bound: true,
            ..self
        }
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.units = self.units.saturating_add(other.units);
        self.unpriced = self.unpriced.saturating_add(other.unpriced);
        self.is_lower_bound |= other.is_lower_bound;
    }

    pub(crate) fn is_at_least(self) -> bool {
        self.is_lower_bound
    }

    pub(crate) fn has_amount(self) -> bool {
        self.units > 0
    }

    pub(crate) fn shown(self, is_partial: bool) -> String {
        if self.units == 0 && self.unpriced > 0 {
            return "No price".to_owned();
        }
        let cents = self.units / UNITS_IN_A_CENT;
        let amount = format!(
            "${}.{:02}",
            cents / CENTS_IN_A_DOLLAR,
            cents % CENTS_IN_A_DOLLAR
        );
        match self.is_lower_bound || is_partial {
            true => format!("\u{2265} {amount}"),
            false => amount,
        }
    }
}
