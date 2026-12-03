use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::acting::{NewSessionParameters, PromptParameters, SessionTarget};
use crate::changes::ChangesParameters;
use crate::initialize::InitializeParameters;
use crate::limits::LimitsParameters;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum HostRequest {
    #[serde(rename = "initialize")]
    Initialize(InitializeParameters),
    #[serde(rename = "session/new")]
    NewSession(NewSessionParameters),
    #[serde(rename = "session/prompt")]
    Prompt(PromptParameters),
    #[serde(rename = "session/close")]
    CloseSession(SessionTarget),
    #[serde(rename = "limits/read")]
    ReadLimits(LimitsParameters),
    #[serde(rename = "changes/read")]
    ReadChanges(ChangesParameters),
}
