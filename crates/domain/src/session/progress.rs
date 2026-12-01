#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    completed: u64,
    total: u64,
}

impl Progress {
    pub fn new(completed: u64, total: u64) -> Option<Self> {
        (total > 0 && completed <= total).then_some(Self { completed, total })
    }

    pub fn completed(self) -> u64 {
        self.completed
    }

    pub fn total(self) -> u64 {
        self.total
    }

    pub fn fraction(self) -> f64 {
        self.completed as f64 / self.total as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_progress_counts_towards_a_total_it_cannot_pass() {
        assert_eq!(Progress::new(5, 0), None);
        assert_eq!(Progress::new(300, 240), None);
        assert_eq!(Progress::new(0, 240).map(Progress::fraction), Some(0.0));
        assert_eq!(Progress::new(60, 240).map(Progress::fraction), Some(0.25));
        assert_eq!(
            Progress::new(u64::MAX, u64::MAX).map(Progress::fraction),
            Some(1.0)
        );
    }
}
