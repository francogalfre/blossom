#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Review {
    Approved,
    ChangesRequested,
    Required,
}

impl Review {
    pub(crate) fn of(decision: &str) -> Option<Self> {
        match decision {
            "APPROVED" => Some(Self::Approved),
            "CHANGES_REQUESTED" => Some(Self::ChangesRequested),
            "REVIEW_REQUIRED" => Some(Self::Required),
            _ => None,
        }
    }

    pub(crate) fn words(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::ChangesRequested => "changes requested",
            Self::Required => "review required",
        }
    }
}
