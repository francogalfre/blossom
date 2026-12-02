use ring::digest::{SHA256, digest as hashed};

use super::hexadecimal::{encoded, is_hexadecimal};

pub(crate) const DIGEST_LENGTH: usize = 64;

pub fn digest(bytes: &[u8]) -> String {
    encoded(hashed(&SHA256, bytes).as_ref())
}

pub(crate) fn is_digest(text: &str) -> bool {
    is_hexadecimal(text, DIGEST_LENGTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_is_the_sha256_of_the_bytes_in_lowercase_digits() {
        assert_eq!(
            digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(digest(b"").len(), DIGEST_LENGTH);
    }
}
