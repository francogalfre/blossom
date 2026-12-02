use std::cmp::Reverse;
use std::collections::BTreeMap;

use blossom_plugin::{Block, Chip, MAXIMUM_TEXT_LENGTH, Meter, Progress, Row, text};

use crate::cost::Cost;
use crate::list::PriceList;
use crate::period::Period;
use crate::response::Response;
use crate::span::Span;
use crate::tokens::Tokens;

const SHOWN: usize = 20;
const UNNAMED_PROJECT: &str = "A project with no readable name";
const UNNAMED_MODEL: &str = "A model the logs do not name";

#[derive(Debug)]
pub struct Tally {
    span: Span,
    prices: &'static PriceList,
    total: Tokens,
    cost: Cost,
    saved: Cost,
    projects: BTreeMap<String, u64>,
    models: BTreeMap<String, (u64, Cost)>,
    days: BTreeMap<i64, (u64, Cost)>,
    read_in_part_before: Option<i64>,
}

impl Tally {
    pub fn new(span: Span, prices: &'static PriceList) -> Self {
        Self {
            span,
            prices,
            total: Tokens::default(),
            cost: Cost::default(),
            saved: Cost::default(),
            projects: BTreeMap::new(),
            models: BTreeMap::new(),
            days: BTreeMap::new(),
            read_in_part_before: None,
        }
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn add(&mut self, response: Response) {
        let used = response.tokens.total();
        if used == 0 || !self.span.holds(response.seconds) {
            return;
        }
        let (cost, saved) = self
            .prices
            .cost(response.model, response.tokens, response.prompt);
        self.total.add(response.tokens);
        self.cost.add(cost);
        self.saved.add(saved);
        let project = self
            .projects
            .entry(response.project.to_owned())
            .or_default();
        *project = project.saturating_add(used);
        let model = self
            .models
            .entry(response.model.unwrap_or_default().to_owned())
            .or_default();
        model.0 = model.0.saturating_add(used);
        model.1.add(cost);
        let day = self
            .days
            .entry(self.span.day_of(response.seconds).start_seconds())
            .or_default();
        day.0 = day.0.saturating_add(used);
        day.1.add(cost);
    }

    pub fn read_in_part_before(&mut self, seconds: i64) {
        self.read_in_part_before = Some(self.read_in_part_before.unwrap_or(i64::MIN).max(seconds));
    }

    pub fn total(&self) -> u64 {
        self.total.total()
    }

    pub fn is_partial(&self) -> bool {
        self.is_partial_after(self.span.start_seconds())
    }

    pub fn indicator(&self) -> String {
        format!(
            "{}{}",
            shortened(self.total()),
            self.mark(self.is_partial())
        )
    }

    pub fn blocks(&self) -> Vec<Block> {
        let mut blocks = vec![self.summary()];
        if !self.models.is_empty() {
            blocks.push(self.by_model());
        }
        if self.span.period() != Period::Today {
            blocks.push(self.by_day());
        }
        if !self.projects.is_empty() {
            blocks.push(self.by_project());
        }
        blocks.push(self.kinds());
        blocks.push(self.span.period().others());
        blocks
    }

    fn summary(&self) -> Block {
        let is_partial = self.is_partial();
        let mut rows = vec![
            row("Tokens", None, self.indicator()),
            row(
                "At list prices",
                Some(format!(
                    "{} prices of {}; an estimate, not a bill",
                    self.prices.provider, self.prices.updated
                )),
                self.cost.shown(is_partial),
            ),
        ];
        if self.saved.has_amount() {
            rows.push(row(
                "Saved by the cache",
                Some("Cache read at the price of input, less what it cost".to_owned()),
                self.saved.shown(is_partial || self.cost.is_at_least()),
            ));
        }
        Block::Rows { rows }
    }

    fn by_model(&self) -> Block {
        let is_partial = self.is_partial();
        let mut models: Vec<(&String, &(u64, Cost))> = self.models.iter().collect();
        models.sort_by_key(|(_, (used, _))| Reverse(*used));
        Block::Rows {
            rows: models
                .into_iter()
                .take(SHOWN)
                .map(|(model, (used, cost))| {
                    row(
                        &text::line(model, MAXIMUM_TEXT_LENGTH)
                            .unwrap_or_else(|| UNNAMED_MODEL.to_owned()),
                        Some(format!(
                            "{}{} tokens",
                            shortened(*used),
                            self.mark(is_partial)
                        )),
                        cost.shown(is_partial),
                    )
                })
                .collect(),
        }
    }

    fn by_day(&self) -> Block {
        let total = self.total();
        Block::Meters {
            meters: self
                .span
                .days()
                .into_iter()
                .map(|day| {
                    let (used, cost) = self
                        .days
                        .get(&day.start_seconds())
                        .copied()
                        .unwrap_or_default();
                    let is_partial = self.is_partial_after(day.start_seconds());
                    Meter {
                        label: day.named(),
                        value: Some(format!(
                            "{}{}, {}",
                            shortened(used),
                            self.mark(is_partial),
                            cost.shown(is_partial)
                        )),
                        progress: Some(share(used, total)),
                    }
                })
                .collect(),
        }
    }

    fn by_project(&self) -> Block {
        let mut projects: Vec<(&String, &u64)> = self.projects.iter().collect();
        projects.sort_by_key(|(_, used)| Reverse(**used));
        let total = self.total();
        let mark = self.mark(self.is_partial());
        Block::Meters {
            meters: projects
                .into_iter()
                .take(SHOWN)
                .map(|(project, used)| Meter {
                    label: text::line(project, MAXIMUM_TEXT_LENGTH)
                        .unwrap_or_else(|| UNNAMED_PROJECT.to_owned()),
                    value: Some(format!("{}{mark}", shortened(*used))),
                    progress: Some(share(*used, total)),
                })
                .collect(),
        }
    }

    fn kinds(&self) -> Block {
        let mut labels = vec![
            format!("Input {}", shortened(self.total.input)),
            format!("Output {}", shortened(self.total.output)),
            format!("Cache written {}", shortened(self.total.cache_written)),
            format!("Cache read {}", shortened(self.total.cache_read)),
        ];
        if self.is_partial() {
            labels.push("Some logs read in part".to_owned());
        }
        Block::Chips {
            chips: labels.into_iter().map(|label| Chip { label }).collect(),
        }
    }

    fn is_partial_after(&self, seconds: i64) -> bool {
        self.read_in_part_before
            .is_some_and(|before| before > seconds)
    }

    fn mark(&self, is_partial: bool) -> &'static str {
        if is_partial { "+" } else { "" }
    }
}

fn shortened(count: u64) -> String {
    let scaled = |divisor: f64, unit: &str| format!("{:.1}{unit}", count as f64 / divisor);
    match count {
        999_950_000.. => scaled(1_000_000_000.0, "B"),
        999_950.. => scaled(1_000_000.0, "M"),
        1_000.. => scaled(1_000.0, "k"),
        _ => count.to_string(),
    }
}

fn row(title: &str, subtitle: Option<String>, value: String) -> Row {
    Row {
        title: title.to_owned(),
        subtitle,
        value: Some(value),
        status: None,
    }
}

fn share(used: u64, total: u64) -> Progress {
    Progress {
        completed: used.min(total),
        total: total.max(1),
    }
}
