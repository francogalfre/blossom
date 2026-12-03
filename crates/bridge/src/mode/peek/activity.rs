use blossom_application::mode;

#[derive(uniffi::Enum)]
pub enum ActivityLine {
    Known { description: String },
    Unknown,
}

impl From<mode::ActivityLine> for ActivityLine {
    fn from(line: mode::ActivityLine) -> Self {
        match line {
            mode::ActivityLine::Known(description) => Self::Known { description },
            mode::ActivityLine::Unknown => Self::Unknown,
        }
    }
}
