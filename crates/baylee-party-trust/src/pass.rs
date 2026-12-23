//! What lets somebody back in without the code.
//!
//! A pass is 32 random bytes made for one person at one party. The host keeps
//! only its mark, so nothing that prints or dumps the host's state shows one.

use crate::TrustError;
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

/// A new pass.
///
/// # Errors
/// [`TrustError::NoKey`] when the system gives no randomness.
pub fn draw() -> Result<[u8; 32], TrustError> {
    let mut pass = [0; 32];
    getrandom::fill(&mut pass).map_err(|_| TrustError::NoKey)?;
    Ok(pass)
}

/// What the host keeps of a pass.
#[derive(Clone, Copy)]
pub struct Mark([u8; 32]);

impl Mark {
    /// The mark of `pass`.
    #[must_use]
    pub fn of(pass: &[u8; 32]) -> Self {
        let mut digest = Sha256::new();
        digest.update(b"baylee/party/pass/v1\0");
        digest.update(pass);
        Self(digest.finalize().into())
    }

    /// Whether this is the mark of the same pass, in the same time whatever
    /// the answer.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pass_is_known_by_its_mark_alone() {
        let (one, two) = (draw().unwrap(), draw().unwrap());
        assert_ne!(one, two);
        assert!(Mark::of(&one).same(&Mark::of(&one)));
        assert!(!Mark::of(&one).same(&Mark::of(&two)));
        assert_ne!(Mark::of(&one).0, one);
    }
}
