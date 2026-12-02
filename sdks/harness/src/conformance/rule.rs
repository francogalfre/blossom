use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Description,
    Declaration,
    Credentials,
    Silence,
    Failure,
    Repeat,
    Host,
    Posting,
    Token,
    Reading,
    Sending,
    Alarm,
    Keeping,
}

impl fmt::Display for Rule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let said = match self {
            Self::Description => "its description is missing or not one plain line",
            Self::Declaration => "what it declares in Cargo.toml does not hold",
            Self::Credentials => "its manifest asks for a place that holds credentials",
            Self::Silence => "without a grant it does not say what it misses",
            Self::Failure => "an answer failed",
            Self::Repeat => "it answered differently when nothing changed",
            Self::Host => "it asked a host its manifest does not list",
            Self::Posting => "it posted to a host its manifest does not name in sends",
            Self::Token => "its token showed, travelled or changed what it did",
            Self::Reading => "it read what it should not",
            Self::Sending => "it sent what it read",
            Self::Alarm => "it held an alarm without its alerts or outside the bounds of the host",
            Self::Keeping => "it kept more than the host allows",
        };
        formatter.write_str(said)
    }
}
