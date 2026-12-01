use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{SessionProgress, SessionStatus, Stage};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "sessionUpdate", rename_all = "snake_case")]
pub enum SessionChange {
    StatusUpdate {
        status: SessionStatus,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    ActivityUpdate {
        activity: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        progress: Option<SessionProgress>,
    },
    SessionInfoUpdate {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        branch: Option<String>,
    },
    StagesUpdate {
        stages: Vec<Stage>,
    },
}
