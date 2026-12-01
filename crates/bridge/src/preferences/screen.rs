use blossom_application::preferences;

#[derive(uniffi::Enum)]
pub enum Screen {
    BuiltIn,
    Main,
}

impl From<preferences::Screen> for Screen {
    fn from(screen: preferences::Screen) -> Self {
        match screen {
            preferences::Screen::BuiltIn => Self::BuiltIn,
            preferences::Screen::Main => Self::Main,
        }
    }
}

impl From<Screen> for preferences::Screen {
    fn from(screen: Screen) -> Self {
        match screen {
            Screen::BuiltIn => Self::BuiltIn,
            Screen::Main => Self::Main,
        }
    }
}
