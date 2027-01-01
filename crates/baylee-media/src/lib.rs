//! A signed inventory of approved Baylee media. Callers supply the pinned
//! public key separately and enforce their own minimum accepted revision.
//!
//! The signed bytes begin with `baylee-media\0` and a version byte, then a
//! big-endian u64 revision, eight (big-endian u32 length, SHA-256) pairs,
//! a big-endian u16 artwork count and the ordered SHA-256 digests. Version
//! 2 adds a u8 count of planes, each with a 36-byte Oracle ID, a u8 length,
//! a UTF-8 name and six (length, SHA-256) pairs. Version 1 has no planes. The final
//! 64 bytes are the Ed25519 signature over all preceding bytes. The domain
//! and version are part of the signed message. No extensions or padding.

#![forbid(unsafe_code)]

mod planes;
mod stickers;
pub use stickers::Sticker;
mod trust;
pub use planes::{PLANE_ORIGIN, PLANE_PATH, Plane, Rendition};
pub use trust::{
    approved, baseline, catalog, configured, install_cached, install_live, previous, verify_release,
};

use ed25519_dalek::{SIGNATURE_LENGTH, Signature, VerifyingKey};
use sha2::{Digest, Sha256};

const DOMAIN: &[u8] = b"baylee-media\0";
const MAX_ARTWORK: usize = 8192;
const MAX_SCENE: u32 = 32 * 1024 * 1024;
const MIN_SIGNED_BYTES: usize = DOMAIN.len() + 1 + 8 + 8 * (4 + 32) + 2 + SIGNATURE_LENGTH;
const V1_MAX: usize = MIN_SIGNED_BYTES + MAX_ARTWORK * 32;

/// Hard upper bound on a complete catalog including its signature.
pub const MAX_SIGNED_BYTES: usize = V1_MAX + planes::MAX_BYTES + stickers::MAX_BYTES;

/// Name of the inventory that includes sticker packs.
pub const STICKER_CATALOG: &str = "catalog-v3.bin";

/// Name of the signed inventory with plane artwork on the media branch.
pub const PLANE_CATALOG: &str = "catalog-v2.bin";

/// One specific encoding of a background animation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scene {
    /// Exact encoded byte length.
    pub length: u32,
    /// SHA-256 over the complete file.
    pub digest: [u8; 32],
}

impl Scene {
    const EMPTY: Self = Self {
        length: 0,
        digest: [0; 32],
    };

    /// Check the entire file, including the container, before parsing it.
    #[must_use]
    pub fn matches(self, bytes: &[u8]) -> bool {
        u32::try_from(bytes.len()) == Ok(self.length) && digest(bytes) == self.digest
    }

    fn read(input: &mut &[u8]) -> Result<Self, Error> {
        Ok(Self {
            length: u32::from_be_bytes(take(input)?),
            digest: take(input)?,
        })
    }

    #[cfg(any(feature = "signing", test))]
    fn write(self, output: &mut Vec<u8>) {
        output.extend_from_slice(&self.length.to_be_bytes());
        output.extend_from_slice(&self.digest);
    }
}

/// A versioned set of approved media. Authorization to use a particular
/// cosmetic is still decided separately by the service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Catalog {
    /// Nonzero revision, compared by the caller against its trusted floor.
    pub revision: u64,
    /// World then tavern, desktop then mobile, AVIF then HEVC.
    pub scenes: [Scene; 8],
    /// Strictly increasing SHA-256 digests, in byte order.
    pub artwork: Vec<[u8; 32]>,
    /// Public paintings in strictly increasing Oracle ID order.
    pub planes: Vec<Plane>,
    /// Public chat pictures, sorted by stable id.
    pub stickers: Vec<Sticker>,
}

/// A rejection never contains the input, keys or signature.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    /// Unsupported domain, version, byte length or count.
    #[error("invalid media catalog format")]
    Format,
    /// The public key or signature was rejected.
    #[error("media catalog signature check failed")]
    Signature,
    /// Reserved zero revision.
    #[error("invalid media catalog revision")]
    Revision,
    /// Invalid byte length or digest for a scene.
    #[error("invalid media scene descriptor")]
    Scene,
    /// The artwork list is too long, unordered, ambiguous or incomplete.
    #[error("invalid media artwork list")]
    Artwork,
    /// Unknown, duplicate, incomplete or oversized plane rendition.
    #[error("invalid media plane list")]
    Plane,
    /// Invalid pack entry, id, duration or file.
    #[error("invalid media sticker list")]
    Sticker,
    /// Incorrect length or a non-hexadecimal character.
    #[error("invalid hexadecimal encoding")]
    Hex,
}

impl Catalog {
    /// The matching inventory for clients which predate plane artwork.
    #[must_use]
    pub fn legacy(&self) -> Self {
        Self {
            revision: self.revision,
            scenes: self.scenes,
            artwork: self.artwork.clone(),
            planes: Vec::new(),
            stickers: Vec::new(),
        }
    }

    /// True for approved artwork in this catalog.
    #[must_use]
    pub fn permits(&self, digest: &[u8; 32]) -> bool {
        self.artwork.binary_search(digest).is_ok()
    }

    /// The descriptor for the selected location, encoding and device class.
    #[must_use]
    pub fn scene(&self, tavern: bool, hevc: bool, mobile: bool) -> Scene {
        self.scenes[4 * usize::from(tavern) + 2 * usize::from(mobile) + usize::from(hevc)]
    }

    fn validate(&self) -> Result<(), Error> {
        if self.revision == 0 {
            return Err(Error::Revision);
        }
        if self.artwork.len() > MAX_ARTWORK
            || self.artwork.first() == Some(&[0; 32])
            || !self.artwork.is_sorted_by(|a, b| a < b)
        {
            return Err(Error::Artwork);
        }
        for (i, scene) in self.scenes.iter().enumerate() {
            if !(1..=MAX_SCENE).contains(&scene.length)
                || scene.digest == [0; 32]
                || self.scenes[..i].iter().any(|s| s.digest == scene.digest)
                || self.permits(&scene.digest)
            {
                return Err(Error::Scene);
            }
        }
        self.validate_planes()?;
        self.validate_stickers()
    }
}

fn take<const N: usize>(input: &mut &[u8]) -> Result<[u8; N], Error> {
    let (field, rest) = input.split_first_chunk::<N>().ok_or(Error::Format)?;
    *input = rest;
    Ok(*field)
}

/// Authenticate a bounded catalog with a trusted Ed25519 public key.
///
/// # Errors
///
/// Rejects a wrong envelope, invalid signature or noncanonical entries.
/// No allocation based on the input count occurs before verification.
pub fn verify(bytes: &[u8], public_key: &[u8; 32]) -> Result<Catalog, Error> {
    if !(MIN_SIGNED_BYTES..=MAX_SIGNED_BYTES).contains(&bytes.len()) {
        return Err(Error::Format);
    }
    let (body, signature) = bytes
        .split_last_chunk::<SIGNATURE_LENGTH>()
        .ok_or(Error::Format)?;
    let mut fields = body.strip_prefix(DOMAIN).ok_or(Error::Format)?;
    let [version] = take(&mut fields)?;
    if !matches!(version, 1..=3)
        || (version == 1 && bytes.len() > V1_MAX)
        || (version == 2 && bytes.len() > V1_MAX + planes::MAX_BYTES)
    {
        return Err(Error::Format);
    }
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| Error::Signature)?;
    key.verify_strict(body, &Signature::from_bytes(signature))
        .map_err(|_| Error::Signature)?;

    let revision = u64::from_be_bytes(take(&mut fields)?);
    let mut scenes = [Scene::EMPTY; 8];
    for scene in &mut scenes {
        *scene = Scene::read(&mut fields)?;
    }
    let count = usize::from(u16::from_be_bytes(take(&mut fields)?));
    if count > MAX_ARTWORK {
        return Err(Error::Artwork);
    }
    let (artwork, mut tail) = fields.split_at_checked(count * 32).ok_or(Error::Format)?;
    let planes = if version >= 2 {
        planes::read(&mut tail)?
    } else {
        Vec::new()
    };
    let stickers = if version == 3 {
        stickers::read(&mut tail)?
    } else {
        Vec::new()
    };
    if !tail.is_empty() {
        return Err(Error::Format);
    }
    let catalog = Catalog {
        revision,
        scenes,
        artwork: artwork.as_chunks::<32>().0.to_vec(),
        planes,
        stickers,
    };
    catalog.validate()?;
    Ok(catalog)
}

/// Encode an already canonical catalog and sign its domain and contents.
///
/// # Errors
///
/// Refuses invalid entries, duplicate digests or a failed signing operation.
#[cfg(any(feature = "signing", test))]
pub fn sign(catalog: &Catalog, key: &ed25519_dalek::SigningKey) -> Result<Vec<u8>, Error> {
    use ed25519_dalek::Signer;

    catalog.validate()?;
    let count = u16::try_from(catalog.artwork.len()).map_err(|_| Error::Artwork)?;
    let mut output = Vec::with_capacity(MIN_SIGNED_BYTES + catalog.artwork.len() * 32);
    output.extend_from_slice(DOMAIN);
    output.push(if !catalog.stickers.is_empty() {
        3
    } else if catalog.planes.is_empty() {
        1
    } else {
        2
    });
    output.extend_from_slice(&catalog.revision.to_be_bytes());
    for scene in &catalog.scenes {
        scene.write(&mut output);
    }
    output.extend_from_slice(&count.to_be_bytes());
    output.extend_from_slice(catalog.artwork.as_flattened());
    if !catalog.planes.is_empty() {
        planes::write(&mut output, &catalog.planes)?;
    }
    if !catalog.stickers.is_empty() {
        stickers::write(&mut output, &catalog.stickers)?;
    }
    let signature = key.try_sign(&output).map_err(|_| Error::Signature)?;
    output.extend_from_slice(&signature.to_bytes());
    Ok(output)
}

/// SHA-256 of exactly these bytes.
#[must_use]
pub fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Encode bytes as lowercase ASCII hexadecimal.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

/// Decode exactly `N` bytes of hexadecimal, accepting either case.
///
/// # Errors
///
/// Rejects the wrong length, whitespace and non-hexadecimal characters.
pub fn from_hex<const N: usize>(text: &str) -> Result<[u8; N], Error> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if pairs.len() != N || !rest.is_empty() {
        return Err(Error::Hex);
    }
    let mut bytes = [0; N];
    for (out, &[high, low]) in bytes.iter_mut().zip(pairs) {
        let digit = |b| char::from(b).to_digit(16).ok_or(Error::Hex);
        *out = (digit(high)? * 16 + digit(low)?) as u8;
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
