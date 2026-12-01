use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};

use super::hexadecimal::encoded;

pub(crate) struct Signer {
    pair: Ed25519KeyPair,
}

impl Signer {
    pub(crate) fn new() -> Self {
        let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .expect("a key of the test could not be made");
        Self {
            pair: Ed25519KeyPair::from_pkcs8(document.as_ref())
                .expect("a key of the test could not be read"),
        }
    }

    pub(crate) fn key(&self) -> String {
        encoded(self.pair.public_key().as_ref())
    }

    pub(crate) fn sign(&self, bytes: &[u8]) -> String {
        encoded(self.pair.sign(bytes).as_ref())
    }
}
