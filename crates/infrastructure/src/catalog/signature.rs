use blossom_application::catalog::CatalogFailure;
use blossom_protocol::catalog::SIGNATURE_LENGTH;
use ring::signature::{ED25519, UnparsedPublicKey};

use super::hexadecimal::decoded;

const KEY_LENGTH: usize = 32;

pub fn is_configured(keys: &[&str]) -> bool {
    !trusted(keys).is_empty()
}

pub(super) fn verify(index: &[u8], signature: &[u8], keys: &[&str]) -> Result<(), CatalogFailure> {
    let trusted = trusted(keys);
    if trusted.is_empty() {
        return Err(CatalogFailure::Unconfigured);
    }
    let signature = std::str::from_utf8(signature)
        .ok()
        .filter(|text| text.len() == SIGNATURE_LENGTH)
        .and_then(decoded)
        .ok_or(CatalogFailure::Unsigned)?;
    let is_signed = trusted.iter().any(|key| {
        UnparsedPublicKey::new(&ED25519, key)
            .verify(index, &signature)
            .is_ok()
    });
    match is_signed {
        true => Ok(()),
        false => Err(CatalogFailure::Unsigned),
    }
}

fn trusted(keys: &[&str]) -> Vec<Vec<u8>> {
    keys.iter()
        .filter_map(|key| decoded(key))
        .filter(|key| key.len() == KEY_LENGTH)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::fixture::Signer;
    use crate::catalog::keys::KEYS;

    #[test]
    fn an_index_signed_by_a_trusted_key_is_signed() {
        let signer = Signer::new();

        assert_eq!(
            verify(b"index", signer.sign(b"index").as_bytes(), &[&signer.key()]),
            Ok(())
        );
    }

    #[test]
    fn any_of_two_keys_during_a_rotation_signs() {
        let old = Signer::new();
        let new = Signer::new();
        let keys = [old.key(), new.key()];
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();

        assert_eq!(
            verify(b"index", old.sign(b"index").as_bytes(), &keys),
            Ok(())
        );
        assert_eq!(
            verify(b"index", new.sign(b"index").as_bytes(), &keys),
            Ok(())
        );
    }

    #[test]
    fn a_signature_of_other_bytes_or_by_another_key_is_refused() {
        let trusted = Signer::new();
        let stranger = Signer::new();
        let key = trusted.key();

        for (index, signature) in [
            (&b"index "[..], trusted.sign(b"index")),
            (&b"index"[..], stranger.sign(b"index")),
        ] {
            assert_eq!(
                verify(index, signature.as_bytes(), &[&key]),
                Err(CatalogFailure::Unsigned)
            );
        }
    }

    #[test]
    fn a_signature_that_is_not_128_lowercase_digits_is_refused() {
        let signer = Signer::new();
        let key = signer.key();
        let signature = signer.sign(b"index");

        for written in [
            String::new(),
            format!("{signature}\n"),
            signature.to_uppercase(),
            signature[..126].to_owned(),
            format!("{signature}00"),
            "z".repeat(128),
        ] {
            assert_eq!(
                verify(b"index", written.as_bytes(), &[&key]),
                Err(CatalogFailure::Unsigned),
                "{written:?}"
            );
        }
    }

    #[test]
    fn without_a_key_nothing_is_trusted_and_the_marker_is_no_key() {
        let signer = Signer::new();

        assert!(!is_configured(&KEYS));
        assert!(!is_configured(&[]));
        assert!(!is_configured(&["00"]));
        assert_eq!(
            verify(b"index", signer.sign(b"index").as_bytes(), &KEYS),
            Err(CatalogFailure::Unconfigured)
        );
    }
}
