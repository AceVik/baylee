//! How two machines at a LAN party come to trust each other without an
//! account, a certificate authority or the internet.
//!
//! The host's screen shows a six-digit code. A guest types it once, and with
//! that both sides know what they need: the host that the guest was let in,
//! the guest that this is the host whose screen they are looking at.
//!
//! 1. The host makes a fresh Ed25519 key for the party ([`host::HostKey`]) and
//!    serves TLS 1.3 with the bare public key (RFC 7250), no certificate.
//! 2. A guest connects without knowing the key yet
//!    ([`tls::to_the_door`]). The connection
//!    is encrypted to *somebody*. Nothing but the code exchange may cross it.
//! 3. Both run OPAQUE over the code ([`knock::Knock`], [`host::CodeLock`]),
//!    with the digest of the host's public key ([`HostId`]) as the server's
//!    identity. The guest uses the key **this connection presented**, the host
//!    its own. A machine in the middle presents another key, so the two
//!    identities differ and the exchange fails on the guest's side before the
//!    guest has proven anything.
//! 4. From then on the guest accepts that key only ([`tls::to_the_party`]).
//!
//! OPAQUE tells a wrong host nothing it could try codes against at home: each
//! guess costs one live attempt, which the party program counts and stops
//! (`baylee-party`). Six digits are enough for that and for nothing else.
//!
//! The crate does no I/O. It never prints a key, a code or an exchange.

#![forbid(unsafe_code)]

mod code;
#[cfg(feature = "host")]
pub mod host;
pub mod knock;
#[cfg(feature = "host")]
pub mod pass;
pub mod tls;

pub use code::JoinCode;

use sha2::{Digest, Sha256};

/// Separates a host's identity from every other SHA-256 in the project.
const HOST_DOMAIN: &[u8] = b"baylee/party/host-key/v1\0";

/// An Ed25519 public key as a `SubjectPublicKeyInfo`: twelve fixed bytes and
/// the key (RFC 8410 §4). The one form a party's host may present.
const ED25519_SPKI: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

/// Why the other side is not trusted, or could not be.
///
/// It says nothing about *which* check failed, because a peer learns from
/// that and a player cannot use it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TrustError {
    /// The code is wrong, or this is not the host that shows it.
    #[error("the code does not fit this host")]
    Refused,
    /// A message or a key does not have the one form it may have.
    #[error("the other side sent something that is not part of the exchange")]
    Malformed,
    /// The operating system gave no randomness, or the key could not be made.
    #[error("no key could be made on this computer")]
    NoKey,
}

/// Which host this is: the digest of its public key.
///
/// It is public and stands for the key everywhere a guest compares one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HostId([u8; 32]);

impl HostId {
    /// The identity of the public key `spki`.
    ///
    /// # Errors
    /// [`TrustError::Malformed`] for anything but an Ed25519 key in its one
    /// encoding: a second encoding of the same key would be a second identity.
    pub fn of_key(spki: &[u8]) -> Result<Self, TrustError> {
        let key = spki
            .strip_prefix(&ED25519_SPKI)
            .ok_or(TrustError::Malformed)?;
        if key.len() != 32 {
            return Err(TrustError::Malformed);
        }
        let mut digest = Sha256::new();
        digest.update(HOST_DOMAIN);
        digest.update(spki);
        Ok(Self(digest.finalize().into()))
    }

    /// The identity somebody trusted has already worked out: the host's own
    /// program, to its client.
    #[must_use]
    pub const fn from_bytes(digest: [u8; 32]) -> Self {
        Self(digest)
    }

    /// Its bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_has_one_form_and_one_identity() {
        let mut spki = ED25519_SPKI.to_vec();
        spki.extend([7; 32]);
        let id = HostId::of_key(&spki).unwrap();
        assert_eq!(id, HostId::of_key(&spki).unwrap());

        let mut other = spki.clone();
        other[43] ^= 1;
        assert_ne!(id, HostId::of_key(&other).unwrap());

        for broken in [&spki[..43], &[], &ED25519_SPKI, &spki[1..]] {
            assert_eq!(HostId::of_key(broken), Err(TrustError::Malformed));
        }
        let mut longer = spki.clone();
        longer.push(0);
        assert_eq!(HostId::of_key(&longer), Err(TrustError::Malformed));
        let mut x25519 = spki;
        x25519[8] = 0x6e;
        assert_eq!(HostId::of_key(&x25519), Err(TrustError::Malformed));
    }
}
