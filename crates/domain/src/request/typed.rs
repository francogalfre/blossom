use crate::text::is_blank;

pub const MOST_TYPED_BYTES: usize = 8 * 1024;

pub fn can_be_sent(typed: &str) -> bool {
    !is_blank(typed) && typed.len() <= MOST_TYPED_BYTES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_text_has_something_to_draw_and_fits_the_limit() {
        assert!(can_be_sent("Keep the tests in Rust"));
        assert!(can_be_sent(&"é".repeat(MOST_TYPED_BYTES / 2)));
        assert!(!can_be_sent(&"é".repeat(MOST_TYPED_BYTES / 2 + 1)));
        assert!(!can_be_sent(" \n\u{200B}"));
    }
}
