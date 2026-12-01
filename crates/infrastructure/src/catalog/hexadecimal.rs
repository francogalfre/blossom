const DIGITS: &[u8; 16] = b"0123456789abcdef";

pub fn encoded(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .map(|digit| char::from(DIGITS[usize::from(digit)]))
        .collect()
}

pub(crate) fn decoded(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    text.as_bytes()
        .chunks(2)
        .map(|pair| Some(value(pair[0])? << 4 | value(pair[1])?))
        .collect()
}

pub(crate) fn is_hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length && decoded(text).is_some()
}

fn value(digit: u8) -> Option<u8> {
    DIGITS
        .iter()
        .position(|known| *known == digit)
        .and_then(|position| u8::try_from(position).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_go_to_lowercase_digits_and_back() {
        let bytes = [0x00, 0x0f, 0xa5, 0xff];

        assert_eq!(encoded(&bytes), "000fa5ff");
        assert_eq!(decoded("000fa5ff"), Some(bytes.to_vec()));
    }

    #[test]
    fn only_pairs_of_lowercase_digits_are_read() {
        for text in ["0", "0F", "zz", "0x00", " 00", "00\n", "\u{0660}\u{0660}"] {
            assert_eq!(decoded(text), None, "{text:?}");
        }
    }
}
