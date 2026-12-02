use super::{Alert, Indicator, Panel, Timer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Indicator(Option<Indicator>),
    Command(Option<Panel>),
    Panel(Panel),
    TimedIndicator { indicator: Indicator, timer: Timer },
    Wake(Option<Alert>),
}
