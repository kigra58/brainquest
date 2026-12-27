use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};

/// 256 bits from the operating system, hex encoded.
pub fn random() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}
