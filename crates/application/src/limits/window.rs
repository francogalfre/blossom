use blossom_domain::time::EpochMilliseconds;

const SAME_RESET: u64 = 60_000;
const WHOLE: f64 = 100.0;
const MILLISECONDS_IN_A_SECOND: u64 = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitWindow {
    pub bucket: String,
    pub used_percent: u8,
    pub window_minutes: u32,
    pub resets_at: EpochMilliseconds,
}

impl LimitWindow {
    pub fn read(
        bucket: String,
        used_percent: f64,
        window_minutes: u32,
        resets_at_seconds: u64,
    ) -> Option<Self> {
        let is_readable = used_percent.is_finite() && used_percent >= 0.0 && window_minutes > 0;
        is_readable.then(|| Self {
            bucket,
            used_percent: used_percent.round().min(WHOLE) as u8,
            window_minutes,
            resets_at: EpochMilliseconds(
                resets_at_seconds.saturating_mul(MILLISECONDS_IN_A_SECOND),
            ),
        })
    }

    pub fn is_the_same_window(&self, other: &Self) -> bool {
        self.bucket == other.bucket
            && self.window_minutes == other.window_minutes
            && self.resets_at.0.abs_diff(other.resets_at.0) <= SAME_RESET
    }

    pub fn has_reset_by(&self, at: EpochMilliseconds) -> bool {
        self.resets_at.0 <= at.0
    }
}
