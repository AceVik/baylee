//! The whole header, including the platform blob, is associated data.
//! Never trust an identity or name just because it parsed.
use crate::{Blob, Error, Secret};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{AeadInOut, KeyInit, inout::InOutBuf},
};
use ed25519_dalek::{Signer, SigningKey};
use hkdf::Hkdf;
use sha2::Sha256;
use uuid::Uuid;
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"BAYQUK01";
const SIGNING: &[u8] = b"baylee/quick/ed25519/v1";
const WRAPPING: &[u8] = b"baylee/quick/master/v1";
const LOGIN: &[u8] = b"baylee/quick/login/v1\0";
const MAX_TEXT: usize = 512;
const MAX_BLOB: usize = 8192;
pub(crate) const MAX_RECORD: usize = 8 + 6 + 2 * MAX_TEXT + 16 + 8 + 16 + MAX_BLOB + 24 + 48;

/// Exact identity of one enrolment. Sign-in names are private metadata.
#[derive(Clone, PartialEq, Eq)]
pub struct Binding {
    /// Canonical origin from the trusted Central configuration.
    pub origin: String,
    /// Central account `UUIDv7`, in network byte order.
    pub account: [u8; 16],
    /// Central vault epoch.
    pub epoch: u64,
    /// Sign-in name, preserved verbatim.
    pub name: String,
    /// Device `UUIDv7` assigned by Central.
    pub device: [u8; 16],
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), Error> {
    out.extend(
        u16::try_from(bytes.len())
            .map_err(|_| Error::Invalid)?
            .to_be_bytes(),
    );
    out.extend(bytes);
    Ok(())
}

impl Binding {
    fn validate(&self) -> Result<(), Error> {
        for text in [&self.origin, &self.name] {
            if text.trim().is_empty() || text.len() > MAX_TEXT || text.contains(char::is_control) {
                return Err(Error::Invalid);
            }
        }
        let url = url::Url::parse(&self.origin).map_err(|_| Error::Invalid)?;
        if url.origin().ascii_serialization() != self.origin
            || !(url.scheme() == "https"
                || url.scheme() == "http"
                    && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")))
        {
            return Err(Error::Invalid);
        }
        for id in [self.account, self.device] {
            let uuid = Uuid::from_bytes(id);
            if uuid.get_version_num() != 7 || uuid.get_variant() != uuid::Variant::RFC4122 {
                return Err(Error::Invalid);
            }
        }
        Ok(())
    }

    fn message(&self, nonce: &[u8; 32]) -> Result<Vec<u8>, Error> {
        self.validate()?;
        let mut bytes = LOGIN.to_vec();
        field(&mut bytes, self.origin.as_bytes())?;
        bytes.extend(self.account);
        bytes.extend(self.device);
        bytes.extend(nonce);
        Ok(bytes)
    }

    /// Sign a fresh Central challenge. Use the configured origin, never one
    /// chosen by a gateway or read unchecked from disk.
    ///
    /// # Errors
    /// Invalid identity or key derivation failure.
    pub fn sign(&self, secret: &Secret, nonce: &[u8; 32]) -> Result<[u8; 64], Error> {
        Ok(secret.signing_key()?.sign(&self.message(nonce)?).to_bytes())
    }
}

impl Secret {
    fn derive(&self, salt: Option<&[u8]>, context: &[u8]) -> Result<Self, Error> {
        let mut key = Self::copy(&[0; 32]);
        Hkdf::<Sha256>::new(salt, self.bytes())
            .expand(context, key.0.as_mut())
            .map_err(|_| Error::Authentication)?;
        Ok(key)
    }

    fn signing_key(&self) -> Result<SigningKey, Error> {
        Ok(SigningKey::from_bytes(self.derive(None, SIGNING)?.bytes()))
    }

    /// Public half for device enrolment. Call on the fresh device secret S.
    ///
    /// # Errors
    /// Key derivation failed.
    pub fn public_key(&self) -> Result<[u8; 32], Error> {
        Ok(self.signing_key()?.verifying_key().to_bytes())
    }

    fn cipher(&self, half: &Self) -> Result<XChaCha20Poly1305, Error> {
        let key = self.derive(Some(half.bytes()), WRAPPING)?;
        Ok(XChaCha20Poly1305::new(key.bytes().into()))
    }
}

/// A bounded local record. Only the wrapped master key and sealed S persist.
pub struct Record {
    binding: Binding,
    blob: Blob,
    nonce: [u8; 24],
    wrapped: [u8; 48],
}

impl Record {
    /// Wrap the master key after Central has assigned the device and supplied H.
    ///
    /// # Errors
    /// Invalid metadata or blob, entropy failure, or key wrapping failure.
    pub fn wrap(
        binding: Binding,
        blob: Blob,
        secret: &Secret,
        half: &Secret,
        master: &[u8; 32],
    ) -> Result<Self, Error> {
        binding.validate()?;
        if !(1..=MAX_BLOB).contains(&blob.0.len()) {
            return Err(Error::Invalid);
        }
        let mut record = Self {
            binding,
            blob,
            nonce: [0; 24],
            wrapped: [0; 48],
        };
        getrandom::fill(&mut record.nonce).map_err(|_| Error::Failed)?;
        // The SDK lends the input. Only ciphertext goes into our buffer.
        let header = record.header()?;
        let (ciphertext, tag) = record.wrapped.split_at_mut(32);
        let auth = secret
            .cipher(half)?
            .encrypt_inout_detached(
                &XNonce::from(record.nonce),
                &header,
                InOutBuf::new(master, ciphertext).map_err(|_| Error::Invalid)?,
            )
            .map_err(|_| Error::Authentication)?;
        tag.copy_from_slice(&auth);
        Ok(record)
    }

    /// Read the metadata. These fields are unauthenticated until open succeeds.
    pub fn binding(&self) -> &Binding {
        &self.binding
    }

    /// Pass to the same system sealer for unlock or removal.
    pub fn blob(&self) -> &Blob {
        &self.blob
    }

    /// Restore only the selected account at the epoch returned by Central.
    ///
    /// # Errors
    /// Wrong binding, device secret, server half, or altered ciphertext.
    pub fn open(
        &self,
        expected: &Binding,
        secret: &Secret,
        half: &Secret,
    ) -> Result<Zeroizing<[u8; 32]>, Error> {
        if &self.binding != expected {
            return Err(Error::Authentication);
        }
        // Decrypt directly into the SDK's return buffer. No plaintext Vec.
        let (ciphertext, tag) = self.wrapped.split_at(32);
        let mut plain = Zeroizing::new([0; 32]);
        secret
            .cipher(half)?
            .decrypt_inout_detached(
                &XNonce::from(self.nonce),
                &self.header()?,
                InOutBuf::new(ciphertext, plain.as_mut_slice()).map_err(|_| Error::Invalid)?,
                tag.try_into().map_err(|_| Error::Invalid)?,
            )
            .map_err(|_| Error::Authentication)?;
        Ok(plain)
    }

    fn header(&self) -> Result<Vec<u8>, Error> {
        let mut bytes = MAGIC.to_vec();
        field(&mut bytes, self.binding.origin.as_bytes())?;
        bytes.extend(self.binding.account);
        bytes.extend(self.binding.epoch.to_be_bytes());
        field(&mut bytes, self.binding.name.as_bytes())?;
        bytes.extend(self.binding.device);
        field(&mut bytes, &self.blob.0)?;
        Ok(bytes)
    }

    /// The versioned on-disk representation, including private sign-in metadata.
    ///
    /// # Errors
    /// An encoded field exceeded the format limit.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut bytes = self.header()?;
        bytes.extend(self.nonce);
        bytes.extend(self.wrapped);
        Ok(bytes)
    }

    /// Parse at most one complete v1 record. Does not authenticate it.
    ///
    /// # Errors
    /// Invalid lengths, metadata, version or trailing data.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_RECORD {
            return Err(Error::Invalid);
        }
        let mut input = Input(bytes.strip_prefix(MAGIC).ok_or(Error::Invalid)?);
        let binding = Binding {
            origin: input.text()?,
            account: input.array()?,
            epoch: u64::from_be_bytes(input.array()?),
            name: input.text()?,
            device: input.array()?,
        };
        binding.validate()?;
        let blob = Blob(input.field(MAX_BLOB)?.to_vec());
        let record = Self {
            binding,
            blob,
            nonce: input.array()?,
            wrapped: input.array()?,
        };
        if !input.0.is_empty() {
            return Err(Error::Invalid);
        }
        Ok(record)
    }
}

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.0
            .split_off(..N)
            .ok_or(Error::Invalid)?
            .try_into()
            .map_err(|_| Error::Invalid)
    }
    fn field(&mut self, max: usize) -> Result<&'a [u8], Error> {
        let size = usize::from(u16::from_be_bytes(self.array()?));
        if !(1..=max).contains(&size) {
            return Err(Error::Invalid);
        }
        self.0.split_off(..size).ok_or(Error::Invalid)
    }
    fn text(&mut self) -> Result<String, Error> {
        std::str::from_utf8(self.field(MAX_TEXT)?)
            .map(str::to_owned)
            .map_err(|_| Error::Invalid)
    }
}

#[cfg(test)]
mod tests;
