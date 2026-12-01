#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HostFunction {
    Fetch,
    Read,
    List,
    Now,
    Settings,
}

impl HostFunction {
    pub(super) const ALL: [Self; 5] = [
        Self::Fetch,
        Self::Read,
        Self::List,
        Self::Now,
        Self::Settings,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Fetch => "fetch",
            Self::Read => "read",
            Self::List => "list",
            Self::Now => "now",
            Self::Settings => "settings",
        }
    }

    pub(super) fn named(name: &[u8]) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|function| function.name().as_bytes() == name)
    }

    pub(super) fn takes_a_request(self) -> bool {
        matches!(self, Self::Fetch | Self::Read | Self::List)
    }
}
