use super::{Indicator, Panel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Indicator(Option<Indicator>),
    Command(Option<Panel>),
    Panel(Panel),
}
