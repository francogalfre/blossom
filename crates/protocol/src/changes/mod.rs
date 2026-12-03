mod change;
mod file;
mod parameters;
mod result;
mod session;
#[cfg(test)]
mod tests;

pub use change::FileChange;
pub use file::ChangedFile;
pub use parameters::ChangesParameters;
pub use result::ChangesResult;
pub use session::SessionChanges;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

pub(crate) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<bool, Source::Error> {
    Ok(Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or_default())
}
