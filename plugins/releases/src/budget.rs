use blossom_plugin::NetworkResponse;

const REMAINING: &str = "x-ratelimit-remaining";
const RESET: &str = "x-ratelimit-reset";
const LONGEST_WINDOW_SECONDS: u64 = 60 * 60;

#[derive(Clone, Copy)]
pub(crate) struct Budget {
    remaining: u64,
    reset_seconds: u64,
}

impl Budget {
    pub(crate) const HEADERS: [&str; 2] = [REMAINING, RESET];

    pub(crate) fn of(response: &NetworkResponse) -> Option<Self> {
        Some(Self {
            remaining: response.headers.get(REMAINING)?.parse().ok()?,
            reset_seconds: response.headers.get(RESET)?.parse().ok()?,
        })
    }

    pub(crate) fn is_spent_at(self, seconds: u64) -> bool {
        self.remaining == 0
            && seconds < self.reset_seconds
            && self.reset_seconds <= seconds.saturating_add(LONGEST_WINDOW_SECONDS)
    }
}
