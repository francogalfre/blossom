use blossom_plugin::StageStatus;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Checks {
    Passing,
    Failing,
    Running,
}

impl Checks {
    pub(crate) fn of(state: &str) -> Option<Self> {
        match state {
            "SUCCESS" => Some(Self::Passing),
            "FAILURE" | "ERROR" => Some(Self::Failing),
            "PENDING" | "EXPECTED" => Some(Self::Running),
            _ => None,
        }
    }

    pub(crate) fn words(self) -> &'static str {
        match self {
            Self::Passing => "checks passing",
            Self::Failing => "checks failing",
            Self::Running => "checks running",
        }
    }

    pub(crate) fn status(self) -> StageStatus {
        match self {
            Self::Passing => StageStatus::Completed,
            Self::Failing => StageStatus::Failed,
            Self::Running => StageStatus::InProgress,
        }
    }
}
