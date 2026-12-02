const FIRST_SECONDS: u64 = 60;
const LONGEST_SECONDS: u64 = 60 * 60;
const MINUTE_SECONDS: u64 = 60;

#[derive(Clone, Copy)]
pub(crate) struct Pause {
    until_seconds: u64,
    length_seconds: u64,
}

impl Pause {
    pub(crate) fn after(previous: Option<Self>, now_seconds: u64) -> Self {
        let length_seconds = previous.map_or(FIRST_SECONDS, |previous| {
            previous
                .length_seconds
                .saturating_mul(2)
                .min(LONGEST_SECONDS)
        });
        Self {
            until_seconds: now_seconds.saturating_add(length_seconds),
            length_seconds,
        }
    }

    pub(crate) fn minutes_left_at(self, now_seconds: u64) -> Option<u64> {
        let is_waiting = now_seconds < self.until_seconds
            && self.until_seconds <= now_seconds.saturating_add(LONGEST_SECONDS);
        is_waiting.then(|| (self.until_seconds - now_seconds).div_ceil(MINUTE_SECONDS))
    }
}
