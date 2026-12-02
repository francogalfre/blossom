#[derive(Clone, Debug)]
pub struct Log {
    pub path: String,
    pub folder: String,
    pub size: u64,
    pub modified_seconds: u64,
}

impl Log {
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }

    pub(crate) fn modified(&self) -> i64 {
        i64::try_from(self.modified_seconds).unwrap_or(i64::MAX)
    }
}
