use std::thread;
use std::time::{Duration, Instant};

pub(super) struct Pace {
    burst: f64,
    per_second: f64,
    allowance: f64,
    counted_at: Instant,
}

impl Pace {
    pub(super) fn new(burst: u32, per_second: u32) -> Self {
        Self {
            burst: f64::from(burst),
            per_second: f64::from(per_second),
            allowance: f64::from(burst),
            counted_at: Instant::now(),
        }
    }

    pub(super) fn wait_for_a_turn(&mut self) {
        self.earn();
        if self.allowance < 1.0 {
            thread::sleep(Duration::from_secs_f64(
                (1.0 - self.allowance) / self.per_second,
            ));
            self.earn();
        }
        self.allowance -= 1.0;
    }

    fn earn(&mut self) {
        let now = Instant::now();
        let earned = now.duration_since(self.counted_at).as_secs_f64() * self.per_second;
        self.allowance = (self.allowance + earned).min(self.burst);
        self.counted_at = now;
    }
}
