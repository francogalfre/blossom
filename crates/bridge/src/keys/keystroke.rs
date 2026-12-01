use blossom_application::keys;

#[derive(uniffi::Record)]
pub struct Keystroke {
    pub typed: String,
    pub latin: Option<String>,
    pub digit_position: Option<u8>,
    pub holds_shift: bool,
    pub holds_another_modifier: bool,
}

impl From<Keystroke> for keys::Keystroke {
    fn from(keystroke: Keystroke) -> Self {
        Self {
            typed: keystroke.typed,
            latin: keystroke.latin,
            digit_position: keystroke.digit_position,
            holds_shift: keystroke.holds_shift,
            holds_another_modifier: keystroke.holds_another_modifier,
        }
    }
}
