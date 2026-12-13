//! Stable keys for character ownership and operator-initiated erasure.
//! A pseudonym is personal data, never a credential or proof of ownership.

use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use uuid::Uuid;

/// Use the signed Central identity even if the gateway mapping changes.
pub fn central(id: Uuid) -> String {
    derive(b"central\0", id.as_bytes())
}

/// Guests and gateway-local accounts use the canonical local account ID.
pub fn local(id: Uuid) -> String {
    derive(b"local\0", id.to_string().as_bytes())
}

fn derive(domain: &[u8], id: &[u8]) -> String {
    let hash = Sha256::new()
        .chain_update(b"baylee/world/owner/v1\0")
        .chain_update(domain)
        .chain_update(id)
        .finalize();
    let mut key = String::with_capacity(64);
    for byte in hash {
        write!(&mut key, "{byte:02x}").expect("writing to a String");
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_domains_are_distinct_and_canonical() {
        let id = Uuid::now_v7();
        assert_ne!(central(id), local(id));
        assert_ne!(local(id), local(Uuid::now_v7()));
        for key in [central(id), local(id)] {
            assert_eq!(key.len(), 64);
            assert!(
                key.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            );
        }
    }
}
