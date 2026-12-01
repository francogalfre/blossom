#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keystroke {
    pub typed: String,
    pub latin: Option<String>,
    pub digit_position: Option<u8>,
    pub holds_shift: bool,
    pub holds_another_modifier: bool,
}
