mod keystroke;

use blossom_application::keys;
pub use keystroke::Keystroke;

#[derive(uniffi::Record)]
pub struct AnswerKey {
    pub character: String,
    pub holds_shift: bool,
}

#[uniffi::export]
pub fn answer_key(keystroke: Keystroke) -> Option<AnswerKey> {
    keys::AnswerKey::pressed(&keystroke.into()).map(AnswerKey::from)
}

impl From<keys::AnswerKey> for AnswerKey {
    fn from(key: keys::AnswerKey) -> Self {
        Self {
            character: key.character.to_string(),
            holds_shift: key.holds_shift,
        }
    }
}
