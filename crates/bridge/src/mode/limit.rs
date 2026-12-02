use blossom_application::mode;

const MILLISECONDS_IN_A_SECOND: u64 = 1000;

#[derive(uniffi::Record)]
pub struct PlanLimit {
    pub used_percent: u8,
    pub window_minutes: u32,
    pub resets_at_seconds: u64,
    pub is_past_the_threshold: bool,
}

impl From<mode::ShownLimit> for PlanLimit {
    fn from(limit: mode::ShownLimit) -> Self {
        Self {
            used_percent: limit.window.used_percent,
            window_minutes: limit.window.window_minutes,
            resets_at_seconds: limit.window.resets_at.0 / MILLISECONDS_IN_A_SECOND,
            is_past_the_threshold: limit.is_past_the_threshold,
        }
    }
}
