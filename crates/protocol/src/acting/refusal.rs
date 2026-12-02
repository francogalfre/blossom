#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRefusal {
    Unable,
    Unknown,
    Held,
    Other,
}

impl SessionRefusal {
    pub const UNABLE: i64 = -32601;
    pub const UNKNOWN: i64 = -32002;
    pub const HELD: i64 = -32010;

    pub fn of(code: i64) -> Self {
        match code {
            Self::UNABLE => Self::Unable,
            Self::UNKNOWN => Self::Unknown,
            Self::HELD => Self::Held,
            _ => Self::Other,
        }
    }
}
