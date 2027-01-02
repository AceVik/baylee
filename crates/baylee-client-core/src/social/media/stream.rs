//! STREAM-BE32 with a 19-byte prefix. The final flag is derived from the exact length.
use super::{Description, FileId, Kind, Media, api};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use zeroize::Zeroizing;

const BLOCK: u32 = 65_536;
const PREFIX: usize = 19;

/// The most bytes of a file of this kind. One more full block would take the
/// sealed file past the service's bound: 8 MiB for a picture, 2 MiB for a
/// recording, 64 MiB for a video.
#[must_use]
pub const fn most(what: Kind) -> u32 {
    match what {
        Kind::Picture => 127 * BLOCK,
        Kind::Voice => 31 * BLOCK,
        Kind::Video => 1023 * BLOCK,
    }
}

/// Exact wire size for a nonempty file within the publication budget.
#[must_use]
pub fn sealed_len(what: Kind, len: u32) -> Option<u32> {
    (1..=most(what))
        .contains(&len)
        .then(|| 19 + len.div_ceil(BLOCK) * (BLOCK + 16))
}

fn nonce(prefix: &[u8; PREFIX], index: u32, last: bool) -> XNonce {
    let mut bytes = [0; 24];
    bytes[..PREFIX].copy_from_slice(prefix);
    bytes[PREFIX..23].copy_from_slice(&index.to_be_bytes());
    bytes[23] = u8::from(last);
    XNonce::from(bytes)
}

impl Media {
    /// What this message calls the file.
    #[must_use]
    pub fn file_id(&self) -> FileId {
        let digest = Sha256::new()
            .chain_update(self.id)
            .chain_update(self.key)
            .chain_update(self.secret)
            .chain_update(self.aad())
            .chain_update(self.sha256);
        FileId(digest.finalize().into())
    }

    fn aad(&self) -> [u8; 6] {
        let mut bytes = [1, self.description.what.byte(), 0, 0, 0, 0];
        bytes[2..].copy_from_slice(&self.len.to_be_bytes());
        bytes
    }

    /// Read one block at a time. Never release a partial file.
    pub fn open(&self, mut source: impl Read) -> Option<Zeroizing<Vec<u8>>> {
        if !self.valid() {
            return None;
        }
        let mut prefix = [0; PREFIX];
        source.read_exact(&mut prefix).ok()?;
        let cipher = XChaCha20Poly1305::new((&self.key).into());
        let mut block = vec![0; usize::try_from(BLOCK + 16).ok()?];
        let count = self.len.div_ceil(BLOCK);
        let len = usize::try_from(self.len).ok()?;
        let mut plain = Zeroizing::new(Vec::with_capacity(len));
        for index in 0..count {
            source.read_exact(&mut block).ok()?;
            let chunk = Zeroizing::new(
                cipher
                    .decrypt(
                        &nonce(&prefix, index, index + 1 == count),
                        Payload {
                            msg: &block,
                            aad: &self.aad(),
                        },
                    )
                    .ok()?,
            );
            let take = chunk.len().min(len - plain.len());
            if chunk[take..].iter().any(|b| *b != 0) {
                return None;
            }
            plain.extend_from_slice(&chunk[..take]);
        }
        (source.read(&mut [0]).ok()? == 0 && self.matches(&plain)).then_some(plain)
    }
}

/// A prepared upload. Keep it intact until a positive receipt or cancellation.
pub struct Sealed {
    file: Media,
    unavailable: std::sync::Mutex<std::collections::BTreeSet<[u8; 16]>>,
    /// The fixed upload announcement.
    pub upload: api::Upload,
    /// Only ciphertext is spooled for the digest in the announcement.
    pub bytes: Vec<u8>,
}

impl Sealed {
    /// Make a fresh key, access secret and nonce prefix for this file.
    pub fn new(description: Description, bytes: &[u8]) -> Option<Self> {
        let mut random = Zeroizing::new([0; 83]);
        getrandom::fill(random.as_mut()).ok()?;
        Self::seal(
            description,
            u32::try_from(bytes.len()).ok()?,
            bytes,
            &random,
        )
    }

    fn seal(
        description: Description,
        len: u32,
        mut input: impl Read,
        random: &[u8; 83],
    ) -> Option<Self> {
        let total = sealed_len(description.what, len)?;
        if !description.valid() {
            return None;
        }
        let mut file = Media {
            description,
            len,
            id: [0; 16],
            key: random[..32].try_into().ok()?,
            secret: random[32..64].try_into().ok()?,
            seq: None,
            sha256: [0; 32],
        };
        let prefix: [u8; PREFIX] = random[64..].try_into().ok()?;
        let cipher = XChaCha20Poly1305::new((&file.key).into());
        let mut digest = Sha256::new();
        let mut bytes = Vec::with_capacity(usize::try_from(total).ok()?);
        bytes.write_all(&prefix).ok()?;
        let mut block = Zeroizing::new(vec![0; usize::try_from(BLOCK).ok()?]);
        let count = len.div_ceil(BLOCK);
        for index in 0..count {
            let take = usize::try_from((len - index * BLOCK).min(BLOCK)).ok()?;
            input.read_exact(&mut block[..take]).ok()?;
            digest.update(&block[..take]);
            block[take..].fill(0);
            let chunk = cipher
                .encrypt(
                    &nonce(&prefix, index, index + 1 == count),
                    Payload {
                        msg: &block,
                        aad: &file.aad(),
                    },
                )
                .ok()?;
            bytes.write_all(&chunk).ok()?;
        }
        if input.read(&mut [0]).ok()? != 0 {
            return None;
        }
        file.sha256 = digest.finalize().into();
        let upload = api::Upload {
            kind: file.description.what,
            bytes: total,
            sha256: Sha256::digest(&bytes).into(),
            access: Sha256::digest(file.secret).into(),
        };
        // What one installation allows is for it to say, this for the format.
        let widest = api::Limits {
            video_bytes: api::MAX_FILE,
            ..api::Limits::default()
        };
        widest.allows(&upload).then_some(Self {
            unavailable: std::sync::Mutex::default(),
            file,
            upload,
            bytes,
        })
    }

    /// Test a possible receipt with the same secret used for this upload.
    pub fn candidate(&self, id: [u8; 16]) -> Option<api::Download> {
        if self.unavailable.lock().ok()?.contains(&id) {
            return None;
        }
        Some(api::Download {
            id,
            ..self.file.download()
        })
    }

    /// Remember a negative answer for this particular upload's capability.
    pub fn unavailable(&self, id: [u8; 16]) {
        if let Ok(mut missing) = self.unavailable.lock() {
            missing.insert(id);
        }
    }

    /// Only a storage receipt supplies a publishable ID.
    pub fn stored(&self, receipt: api::Stored) -> Option<Media> {
        let mut file = self.file.clone();
        file.id = receipt.id;
        (receipt.expires > 0 && file.valid()).then_some(file)
    }
}

#[cfg(test)]
mod tests;
