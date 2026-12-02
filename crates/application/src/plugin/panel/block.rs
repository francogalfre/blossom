use super::{Button, Link, Meter, Row, TimedRow};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Rows(Vec<Row>),
    Chips(Vec<String>),
    Code(String),
    Buttons(Vec<Button>),
    Meters(Vec<Meter>),
    Links(Vec<Link>),
    Timers(Vec<TimedRow>),
}
