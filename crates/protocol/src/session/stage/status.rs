use schemars::JsonSchema;
use serde::de::value::{Error, StrDeserializer};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

pub(crate) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<StageStatus, Source::Error> {
    let status = String::deserialize(deserializer)?;
    Ok(
        StageStatus::deserialize(StrDeserializer::<Error>::new(&status))
            .unwrap_or(StageStatus::Pending),
    )
}
