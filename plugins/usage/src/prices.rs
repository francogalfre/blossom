use blossom_ledger::{Longer, Price, PriceList, Rates};

pub(crate) static ANTHROPIC: PriceList = PriceList {
    provider: "Anthropic",
    updated: "2 December 2026",
    prices: &[
        priced("claude-fable-5-2", FABLE_5_2),
        priced("claude-mythos-5-2", FABLE_5_2),
        priced("claude-fable-5-1", FABLE_5_1),
        priced("claude-mythos-5-1", FABLE_5_1),
        priced("claude-fable-5", FABLE_5),
        priced("claude-mythos-5", FABLE_5),
        priced("claude-opus-5-5", OPUS_5_5),
        priced("claude-opus-5", OPUS_4_5),
        priced("claude-opus-4-8", OPUS_4_5),
        priced("claude-opus-4-7", OPUS_4_5),
        priced("claude-opus-4-6", OPUS_4_5),
        priced("claude-opus-4-5", OPUS_4_5),
        priced("claude-opus-4-1", OPUS_4),
        priced("claude-opus-4", OPUS_4),
        priced("claude-sonnet-5-5", SONNET_5_5),
        priced("claude-sonnet-5", SONNET_5),
        priced("claude-sonnet-4-6", SONNET_4),
        priced("claude-sonnet-4-5", SONNET_4),
        priced("claude-sonnet-4", SONNET_4),
        Price {
            model: "claude-haiku-5-5",
            rates: HAIKU_5_5,
            longer: Some(Longer {
                prompt_above: 100_000,
                rates: Some(HAIKU_5_5_LONGER),
            }),
        },
        priced("claude-haiku-4-5", HAIKU_4_5),
    ],
};

const FABLE_5_2: Rates = rates(8_000_000, 10_000_000, 16_000_000, 200_000, 40_000_000);
const FABLE_5_1: Rates = rates(10_000_000, 12_500_000, 20_000_000, 250_000, 50_000_000);
const FABLE_5: Rates = rates(10_000_000, 12_500_000, 20_000_000, 1_000_000, 50_000_000);
const OPUS_5_5: Rates = rates(4_000_000, 5_000_000, 8_000_000, 200_000, 20_000_000);
const OPUS_4_5: Rates = rates(5_000_000, 6_250_000, 10_000_000, 500_000, 25_000_000);
const OPUS_4: Rates = rates(15_000_000, 18_750_000, 30_000_000, 1_500_000, 75_000_000);
const SONNET_5_5: Rates = rates(2_000_000, 2_500_000, 4_000_000, 100_000, 10_000_000);
const SONNET_5: Rates = rates(2_000_000, 2_500_000, 4_000_000, 200_000, 10_000_000);
const SONNET_4: Rates = rates(3_000_000, 3_750_000, 6_000_000, 300_000, 15_000_000);
const HAIKU_5_5: Rates = rates(100_000, 125_000, 200_000, 10_000, 500_000);
const HAIKU_5_5_LONGER: Rates = rates(500_000, 625_000, 1_000_000, 50_000, 2_500_000);
const HAIKU_4_5: Rates = rates(1_000_000, 1_250_000, 2_000_000, 100_000, 5_000_000);

const fn priced(model: &'static str, rates: Rates) -> Price {
    Price {
        model,
        rates,
        longer: None,
    }
}

const fn rates(
    input: u64,
    five_minute_write: u64,
    one_hour_write: u64,
    cache_read: u64,
    output: u64,
) -> Rates {
    Rates {
        input,
        output,
        cache_read: Some(cache_read),
        cache_written_short: Some(five_minute_write),
        cache_written_long: Some(one_hour_write),
    }
}
