#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HostFunction {
    Fetch,
    Read,
    List,
    Now,
    Settings,
    Alarm,
    Recall,
    Remember,
}

impl HostFunction {
    pub(super) const ALL: [Self; 8] = [
        Self::Fetch,
        Self::Read,
        Self::List,
        Self::Now,
        Self::Settings,
        Self::Alarm,
        Self::Recall,
        Self::Remember,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Fetch => "fetch",
            Self::Read => "read",
            Self::List => "list",
            Self::Now => "now",
            Self::Settings => "settings",
            Self::Alarm => "alarm",
            Self::Recall => "recall",
            Self::Remember => "remember",
        }
    }

    pub(super) fn named(name: &[u8]) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|function| function.name().as_bytes() == name)
    }

    pub(super) fn takes_a_request(self) -> bool {
        matches!(
            self,
            Self::Fetch | Self::Read | Self::List | Self::Alarm | Self::Remember
        )
    }
}
