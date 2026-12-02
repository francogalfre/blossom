use serde::Deserialize;

#[derive(Clone, Copy, Default, Deserialize)]
pub(crate) struct Tokens {
    #[serde(default, rename = "input_tokens")]
    pub(crate) input: u64,
    #[serde(default, rename = "output_tokens")]
    pub(crate) output: u64,
    #[serde(default, rename = "cache_creation_input_tokens")]
    pub(crate) cache_written: u64,
    #[serde(default, rename = "cache_read_input_tokens")]
    pub(crate) cache_read: u64,
}

impl Tokens {
    pub(crate) fn total(self) -> u64 {
        self.input
            .saturating_add(self.output)
            .saturating_add(self.cache_written)
            .saturating_add(self.cache_read)
    }

    pub(crate) fn largest(self, other: Self) -> Self {
        Self {
            input: self.input.max(other.input),
            output: self.output.max(other.output),
            cache_written: self.cache_written.max(other.cache_written),
            cache_read: self.cache_read.max(other.cache_read),
        }
    }

    pub(crate) fn beyond(self, earlier: Self) -> Self {
        Self {
            input: self.input.saturating_sub(earlier.input),
            output: self.output.saturating_sub(earlier.output),
            cache_written: self.cache_written.saturating_sub(earlier.cache_written),
            cache_read: self.cache_read.saturating_sub(earlier.cache_read),
        }
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.input = self.input.saturating_add(other.input);
        self.output = self.output.saturating_add(other.output);
        self.cache_written = self.cache_written.saturating_add(other.cache_written);
        self.cache_read = self.cache_read.saturating_add(other.cache_read);
    }
}
