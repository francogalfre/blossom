use std::collections::BTreeMap;

use blossom_plugin::{Refusal, StageStatus, network};

use crate::page::Page;
use crate::service::Service;

const ANSWERED: u16 = 200;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Health {
    Operational,
    Degraded,
    PartialOutage,
    MajorOutage,
    Maintenance,
    Unknown,
    Unreachable,
    Unreadable,
    NotChecked,
}

impl Health {
    pub(crate) fn of(service: &Service) -> Self {
        let headers = BTreeMap::from([("accept".to_owned(), "application/json".to_owned())]);
        match network::get(&service.address(), headers) {
            Err(Refusal::NotGranted) => Self::NotChecked,
            Err(_) => Self::Unreachable,
            Ok(response) if response.status != ANSWERED => Self::Unreachable,
            Ok(response) => match serde_json::from_str::<Page>(&response.body) {
                Ok(page) => Self::from_indicator(&page.status.indicator),
                Err(_) => Self::Unreadable,
            },
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Operational => "Operational",
            Self::Degraded => "Degraded",
            Self::PartialOutage => "Partial outage",
            Self::MajorOutage => "Major outage",
            Self::Maintenance => "Maintenance",
            Self::Unknown => "Unknown state",
            Self::Unreachable => "Unreachable",
            Self::Unreadable => "Unreadable",
            Self::NotChecked => "Not checked",
        }
    }

    pub(crate) fn status(self) -> Option<StageStatus> {
        match self {
            Self::Operational => Some(StageStatus::Completed),
            Self::Degraded | Self::PartialOutage | Self::MajorOutage => Some(StageStatus::Failed),
            Self::Maintenance
            | Self::Unknown
            | Self::Unreachable
            | Self::Unreadable
            | Self::NotChecked => None,
        }
    }

    pub(crate) fn has_an_incident(self) -> bool {
        matches!(
            self,
            Self::Degraded | Self::PartialOutage | Self::MajorOutage
        )
    }

    pub(crate) fn is_unknown(self) -> bool {
        matches!(self, Self::Unknown | Self::Unreachable | Self::Unreadable)
    }

    fn from_indicator(indicator: &str) -> Self {
        match indicator {
            "none" => Self::Operational,
            "minor" => Self::Degraded,
            "major" => Self::PartialOutage,
            "critical" => Self::MajorOutage,
            "maintenance" => Self::Maintenance,
            _ => Self::Unknown,
        }
    }
}
