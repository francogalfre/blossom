#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_written: u64,
    pub cache_written_short: u64,
    pub cache_written_long: u64,
}

impl Tokens {
    pub fn total(self) -> u64 {
        self.input
            .saturating_add(self.output)
            .saturating_add(self.cache_written)
            .saturating_add(self.cache_read)
    }

    pub fn prompt(self) -> u64 {
        self.input
            .saturating_add(self.cache_written)
            .saturating_add(self.cache_read)
    }

    pub fn largest(self, other: Self) -> Self {
        Self {
            input: self.input.max(other.input),
            output: self.output.max(other.output),
            cache_read: self.cache_read.max(other.cache_read),
            cache_written: self.cache_written.max(other.cache_written),
            cache_written_short: self.cache_written_short.max(other.cache_written_short),
            cache_written_long: self.cache_written_long.max(other.cache_written_long),
        }
    }

    pub fn beyond(self, earlier: Self) -> Self {
        Self {
            input: self.input.saturating_sub(earlier.input),
            output: self.output.saturating_sub(earlier.output),
            cache_read: self.cache_read.saturating_sub(earlier.cache_read),
            cache_written: self.cache_written.saturating_sub(earlier.cache_written),
            cache_written_short: self
                .cache_written_short
                .saturating_sub(earlier.cache_written_short),
            cache_written_long: self
                .cache_written_long
                .saturating_sub(earlier.cache_written_long),
        }
    }

    pub(crate) fn cache_written_unsorted(self) -> u64 {
        self.cache_written
            .saturating_sub(self.cache_written_short)
            .saturating_sub(self.cache_written_long)
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.input = self.input.saturating_add(other.input);
        self.output = self.output.saturating_add(other.output);
        self.cache_read = self.cache_read.saturating_add(other.cache_read);
        self.cache_written = self.cache_written.saturating_add(other.cache_written);
        self.cache_written_short = self
            .cache_written_short
            .saturating_add(other.cache_written_short);
        self.cache_written_long = self
            .cache_written_long
            .saturating_add(other.cache_written_long);
    }
}
