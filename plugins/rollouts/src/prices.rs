use blossom_ledger::{Longer, Price, PriceList, Rates};

const LONG_CONTEXT_ABOVE: u64 = 272_000;

pub(crate) static OPENAI: PriceList = PriceList {
    provider: "OpenAI",
    updated: "2 December 2026",
    prices: &[
        longer(
            "gpt-6.2-astra",
            written(8_000_000, 40_000_000, 400_000, 10_000_000, 20_000_000),
            written(16_000_000, 60_000_000, 800_000, 20_000_000, 40_000_000),
        ),
        longer(
            "gpt-6.2-sol",
            written(2_000_000, 10_000_000, 100_000, 2_500_000, 5_000_000),
            written(4_000_000, 15_000_000, 200_000, 5_000_000, 10_000_000),
        ),
        longer(
            "gpt-6-astra",
            written(10_000_000, 50_000_000, 1_000_000, 12_500_000, 25_000_000),
            written(20_000_000, 75_000_000, 2_000_000, 25_000_000, 50_000_000),
        ),
        longer(
            "gpt-6.1-sol",
            written(2_000_000, 10_000_000, 100_000, 2_500_000, 5_000_000),
            written(4_000_000, 15_000_000, 200_000, 5_000_000, 10_000_000),
        ),
        longer(
            "gpt-6.1-terra",
            written(1_000_000, 5_000_000, 50_000, 1_250_000, 2_500_000),
            written(2_000_000, 7_500_000, 100_000, 2_500_000, 5_000_000),
        ),
        longer(
            "gpt-6-luna",
            written(100_000, 500_000, 10_000, 125_000, 250_000),
            written(200_000, 750_000, 20_000, 250_000, 500_000),
        ),
        longer(
            "gpt-6-sol",
            written(2_000_000, 10_000_000, 200_000, 2_500_000, 5_000_000),
            written(4_000_000, 15_000_000, 400_000, 5_000_000, 10_000_000),
        ),
        longer(
            "gpt-5.6-sol",
            written(5_000_000, 30_000_000, 500_000, 6_250_000, 12_500_000),
            written(10_000_000, 45_000_000, 1_000_000, 12_500_000, 25_000_000),
        ),
        longer(
            "gpt-5.6-terra",
            written(2_000_000, 12_000_000, 200_000, 2_500_000, 5_000_000),
            written(4_000_000, 18_000_000, 400_000, 5_000_000, 10_000_000),
        ),
        longer(
            "gpt-5.6-luna",
            written(200_000, 1_200_000, 20_000, 250_000, 500_000),
            written(400_000, 1_800_000, 40_000, 500_000, 1_000_000),
        ),
        longer(
            "gpt-5.5",
            cached(5_000_000, 30_000_000, Some(500_000)),
            cached(10_000_000, 45_000_000, Some(1_000_000)),
        ),
        longer(
            "gpt-5.5-pro",
            cached(30_000_000, 180_000_000, None),
            cached(60_000_000, 270_000_000, None),
        ),
        longer(
            "gpt-5.4",
            cached(2_500_000, 15_000_000, Some(250_000)),
            cached(5_000_000, 22_500_000, Some(500_000)),
        ),
        longer(
            "gpt-5.4-pro",
            cached(30_000_000, 180_000_000, None),
            cached(60_000_000, 270_000_000, None),
        ),
        single("gpt-5.4-mini", cached(750_000, 4_500_000, Some(75_000))),
        single("gpt-5.4-nano", cached(200_000, 1_250_000, Some(20_000))),
        single(
            "gpt-5.3-codex",
            cached(1_750_000, 14_000_000, Some(175_000)),
        ),
        single("gpt-5.2", cached(1_750_000, 14_000_000, Some(175_000))),
        single("gpt-5.2-pro", cached(21_000_000, 168_000_000, None)),
        single("gpt-5.1", cached(1_250_000, 10_000_000, Some(125_000))),
        single("gpt-5", cached(1_250_000, 10_000_000, Some(125_000))),
        single("gpt-5-mini", cached(250_000, 2_000_000, Some(25_000))),
        single("gpt-5-nano", cached(50_000, 400_000, Some(5_000))),
        single("gpt-5-pro", cached(15_000_000, 120_000_000, None)),
        single("gpt-4.1", cached(2_000_000, 8_000_000, Some(500_000))),
        single("gpt-4.1-mini", cached(400_000, 1_600_000, Some(100_000))),
        single("gpt-4o", cached(2_500_000, 10_000_000, Some(1_250_000))),
        single("gpt-4o-mini", cached(150_000, 600_000, Some(75_000))),
        single("o3-pro", cached(20_000_000, 80_000_000, None)),
        single("o3", cached(2_000_000, 8_000_000, Some(500_000))),
    ],
};

const fn single(model: &'static str, rates: Rates) -> Price {
    Price {
        model,
        rates,
        longer: None,
    }
}

const fn longer(model: &'static str, rates: Rates, long_context: Rates) -> Price {
    Price {
        model,
        rates,
        longer: Some(Longer {
            prompt_above: LONG_CONTEXT_ABOVE,
            rates: Some(long_context),
        }),
    }
}

const fn cached(input: u64, output: u64, cache_read: Option<u64>) -> Rates {
    Rates {
        input,
        output,
        cache_read,
        cache_written_short: None,
        cache_written_long: None,
    }
}

const fn written(
    input: u64,
    output: u64,
    cache_read: u64,
    thirty_minute_write: u64,
    twelve_hour_write: u64,
) -> Rates {
    Rates {
        input,
        output,
        cache_read: Some(cache_read),
        cache_written_short: Some(thirty_minute_write),
        cache_written_long: Some(twelve_hour_write),
    }
}
