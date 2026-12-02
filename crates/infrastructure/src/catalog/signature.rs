use blossom_application::catalog::CatalogFailure;
use blossom_protocol::catalog::SIGNATURE_LENGTH;
use ring::signature::{ED25519, UnparsedPublicKey};

use super::hexadecimal::decoded;

const KEY_LENGTH: usize = 32;
const SMALL_ORDER_POINTS: [&str; 7] = [
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0100000000000000000000000000000000000000000000000000000000000000",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
];
const SIGN_BIT: u8 = 0x80;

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
        .filter(|key| key.len() == KEY_LENGTH && !is_of_small_order(key))
        .collect()
}

fn is_of_small_order(key: &[u8]) -> bool {
    let mut point = key.to_vec();
    if let Some(last) = point.last_mut() {
        *last &= !SIGN_BIT;
    }
    SMALL_ORDER_POINTS
        .iter()
        .filter_map(|known| decoded(known))
        .any(|known| known == point)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::fixture::Signer;
    use crate::catalog::hexadecimal::encoded;
    use crate::catalog::keys::{KEYS, MARKER};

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
    fn a_key_of_small_order_trusts_nothing_and_a_forgery_with_it_is_refused() {
        let identity = format!("01{}", "00".repeat(31));
        let forged = format!("01{}", "00".repeat(63));

        for weak in SMALL_ORDER_POINTS {
            assert!(!is_configured(&[weak]), "{weak}");
            let mut signed = decoded(weak).unwrap();
            signed[KEY_LENGTH - 1] |= SIGN_BIT;
            assert!(!is_configured(&[&encoded(&signed)]), "{weak}");
        }
        assert_eq!(
            verify(b"any index", forged.as_bytes(), &[&identity]),
            Err(CatalogFailure::Unconfigured)
        );
    }

    #[test]
    fn every_key_blossom_ships_is_the_marker_or_a_key_it_can_trust() {
        for key in KEYS {
            assert!(key == MARKER || is_configured(&[key]), "{key}");
        }
    }

    #[test]
    fn without_a_key_nothing_is_trusted_and_the_marker_is_no_key() {
        let signer = Signer::new();

        assert!(!is_configured(&[MARKER]));
        assert!(!is_configured(&[]));
        assert!(!is_configured(&["00"]));
        assert_eq!(
            verify(b"index", signer.sign(b"index").as_bytes(), &[MARKER]),
            Err(CatalogFailure::Unconfigured)
        );
    }
}
