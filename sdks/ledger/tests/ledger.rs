use blossom_ledger::{
    Date, Longer, Period, Price, PriceList, Rates, Response, Span, Tally, Tokens, seconds,
};
use blossom_plugin::{Block, Moment};

const NOON_OF_THE_FIRST_OF_DECEMBER: u64 = 1_796_126_400;
const RATES: Rates = Rates {
    input: 3_000_000,
    output: 15_000_000,
    cache_read: Some(300_000),
    cache_written_short: Some(3_750_000),
    cache_written_long: None,
};
static PRICES: PriceList = PriceList {
    provider: "Someone",
    updated: "2 December 2026",
    prices: &[
        Price {
            model: "model-4",
            rates: RATES,
            longer: Some(Longer {
                prompt_above: 1_000,
                rates: None,
            }),
        },
        Price {
            model: "model-4-1",
            rates: RATES,
            longer: None,
        },
    ],
};

#[test]
fn a_date_and_its_days_since_1970_are_the_same_both_ways() {
    for days in [-719_468, -1, 0, 59, 20_423, 20_788, 2_932_896] {
        assert_eq!(Date::of(days).days(), days);
    }
    assert_eq!(
        Date::of(20_788),
        Date {
            year: 2026,
            month: 12,
            day: 1
        }
    );
    assert_eq!(Date::of(20_788).weekday(), "Tuesday");
    assert_eq!(
        seconds("2026-12-01T12:00:00.000Z"),
        Some(NOON_OF_THE_FIRST_OF_DECEMBER as i64)
    );
    assert_eq!(seconds("2026-13-01T12:00:00"), None);
    assert_eq!(seconds("2026-12-01 12:00:00"), None);
}

#[test]
fn a_model_is_priced_only_by_its_name_or_a_dated_snapshot() {
    assert!(PRICES.find("model-4").is_some());
    assert!(PRICES.find("Provider/MODEL-4-20250514").is_some());
    assert!(PRICES.find("model-4-2025-05-14").is_some());
    assert_eq!(
        PRICES.find("model-4-1-20250805").map(|price| price.model),
        Some("model-4-1")
    );
    assert!(PRICES.find("model-4-2").is_none());
    assert!(PRICES.find("model-4-codex").is_none());
    assert!(PRICES.find("model-40").is_none());
}

#[test]
fn what_it_cannot_price_makes_the_cost_a_lower_bound() {
    let mut tally = Tally::new(span(Period::Today), &PRICES);
    let priced = Tokens {
        input: 400,
        output: 100,
        cache_read: 1_000_000,
        ..Tokens::default()
    };
    tally.add(response("model-4-1", priced, 1_000_400));
    assert_eq!(summary(&tally), ["1.0M", "$0.30", "$2.70"]);

    tally.add(response("unknown", priced, 400));
    assert_eq!(
        summary(&tally),
        ["2.0M", "\u{2265} $0.30", "\u{2265} $2.70"]
    );

    let mut written = Tally::new(span(Period::Today), &PRICES);
    let unsorted = Tokens {
        cache_written: 1_000_000,
        ..Tokens::default()
    };
    written.add(response("model-4-1", unsorted, 1_000_000));
    assert_eq!(summary(&written), ["1.0M", "\u{2265} $3.75"]);

    let mut longer = Tally::new(span(Period::Today), &PRICES);
    longer.add(response("model-4", priced, 1_000_400));
    assert_eq!(summary(&longer), ["1.0M", "No price"]);
}

#[test]
fn a_day_read_in_part_is_marked_and_the_days_after_it_are_whole() {
    let mut tally = Tally::new(span(Period::Week), &PRICES);
    let tokens = Tokens {
        input: 1_000,
        ..Tokens::default()
    };
    tally.add(response("model-4-1", tokens, 1_000));
    tally.read_in_part_before(NOON_OF_THE_FIRST_OF_DECEMBER as i64 - 86_400);
    let blocks = tally.blocks();
    let Some(Block::Meters { meters }) = blocks.get(2) else {
        panic!("the week has no days: {blocks:?}");
    };
    let days: Vec<(&str, &str)> = meters
        .iter()
        .map(|meter| {
            (
                meter.label.as_str(),
                meter.value.as_deref().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        days,
        [
            ("Wednesday 25 November", "0+, \u{2265} $0.00"),
            ("Thursday 26 November", "0+, \u{2265} $0.00"),
            ("Friday 27 November", "0+, \u{2265} $0.00"),
            ("Saturday 28 November", "0+, \u{2265} $0.00"),
            ("Sunday 29 November", "0+, \u{2265} $0.00"),
            ("Monday 30 November", "0+, \u{2265} $0.00"),
            ("Tuesday 1 December", "1.0k, $0.00"),
        ]
    );
    assert_eq!(tally.indicator(), "1.0k+");
}

fn span(period: Period) -> Span {
    Span::of(
        period,
        Moment {
            seconds: NOON_OF_THE_FIRST_OF_DECEMBER,
            offset_seconds: 0,
        },
    )
}

fn response(model: &str, tokens: Tokens, prompt: u64) -> Response<'_> {
    Response {
        seconds: NOON_OF_THE_FIRST_OF_DECEMBER as i64,
        project: "notch",
        model: Some(model),
        tokens,
        prompt,
    }
}

fn summary(tally: &Tally) -> Vec<String> {
    match tally.blocks().first() {
        Some(Block::Rows { rows }) => rows
            .iter()
            .map(|row| row.value.clone().unwrap_or_default())
            .collect(),
        other => panic!("the tally has no summary: {other:?}"),
    }
}
