//! What a chat file is called on a device: sixteen hex digits that come from
//! the account's vault key, and so say nothing of who, what or when.

use zeroize::Zeroizing;

use crate::social::{media::FileId, sealing::hex};

/// A file's name on this device.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileName(pub(super) [u8; 8]);

impl FileName {
    /// Exactly the spelling [`std::fmt::Display`] writes.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut name = [0; 8];
        if text.len() != 16 {
            return None;
        }
        for (byte, pair) in name.iter_mut().zip(text.as_bytes().as_chunks::<2>().0) {
            let digit = |c: u8| match c {
                b'0'..=b'9' => Some(c - b'0'),
                b'a'..=b'f' => Some(c - b'a' + 10),
                _ => None,
            };
            *byte = digit(pair[0])? << 4 | digit(pair[1])?;
        }
        Some(Self(name))
    }
}

impl std::fmt::Display for FileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&hex(&self.0))
    }
}

impl std::fmt::Debug for FileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FileName(..)")
    }
}

/// Gives an account's files their names.
#[derive(Clone)]
pub struct Namer(Zeroizing<[u8; 32]>);

impl Namer {
    pub(in crate::social) fn new(vault_key: &[u8; 32]) -> Self {
        Self(Zeroizing::new(*vault_key))
    }

    /// The name of the file a message names.
    #[must_use]
    pub fn name(&self, file: &FileId) -> FileName {
        // No conversation's id begins like this.
        let what = format!("file:{}", hex(&file.0));
        let name = baylee_seal::history_name(&self.0, &what);
        FileName::parse(&name).unwrap_or(FileName([0; 8]))
    }
}

impl std::fmt::Debug for Namer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Namer(..)")
    }
}
