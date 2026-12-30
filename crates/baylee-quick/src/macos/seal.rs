//! A single-use P-256 sender. Only its public point, nonce and sealed bytes
//! travel to the recipient. The opaque Enclave representation lives separately.
use super::{Point, Result};
use crate::Secret;
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
    agreement::{self, ECDH_P256, EphemeralPrivateKey, UnparsedPublicKey},
    hkdf::{HKDF_SHA256, Salt},
    rand::{SecureRandom, SystemRandom},
};
use std::io::{Read, Write};
use zeroize::Zeroizing;

const INFO: &[u8] = b"baylee/quick/enclave/v1";
#[cfg(test)]
const TEST: [u8; 32] = [42; 32];

pub struct Envelope {
    pub peer: Point,
    nonce: [u8; 12],
    ciphertext: [u8; 48],
}

fn key(shared: &[u8], peer: &Point) -> Result<LessSafeKey> {
    let prk = Salt::new(HKDF_SHA256, INFO).extract(shared);
    let info = [peer.as_slice()];
    let derived = prk.expand(&info, &AES_256_GCM)?;
    Ok(LessSafeKey::new(UnboundKey::from(derived)))
}

impl Envelope {
    pub fn seal(recipient: &Point, plaintext: &[u8; 32]) -> Result<Self> {
        let rng = SystemRandom::new();
        let private = EphemeralPrivateKey::generate(&ECDH_P256, &rng)?;
        let peer = private.compute_public_key()?.as_ref().try_into()?;
        let public = UnparsedPublicKey::new(&ECDH_P256, recipient);
        let cipher = agreement::agree_ephemeral(private, &public, |raw| key(raw, &peer))??;
        let mut nonce = [0; 12];
        rng.fill(&mut nonce)?;
        let mut ciphertext = Zeroizing::new([0; 48]);
        ciphertext[..32].copy_from_slice(plaintext);
        let tag = cipher.seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(INFO),
            &mut ciphertext[..32],
        )?;
        ciphertext[32..].copy_from_slice(tag.as_ref());
        Ok(Self {
            peer,
            nonce,
            ciphertext: *ciphertext,
        })
    }

    pub fn open(&self, shared: &[u8]) -> Result<Secret> {
        let mut buffer = Zeroizing::new(self.ciphertext);
        let plaintext = key(shared, &self.peer)?.open_in_place(
            Nonce::assume_unique_for_key(self.nonce),
            Aad::from(INFO),
            buffer.as_mut(),
        )?;
        Ok(Secret::copy(plaintext[..].try_into()?))
    }

    pub fn write(&self, mut pipe: impl Write) -> Result<()> {
        pipe.write_all(&self.peer)?;
        pipe.write_all(&self.nonce)?;
        pipe.write_all(&self.ciphertext)?;
        Ok(())
    }

    pub fn read(mut pipe: impl Read) -> Result<Self> {
        let mut packet = Self {
            peer: [0; 65],
            nonce: [0; 12],
            ciphertext: [0; 48],
        };
        pipe.read_exact(&mut packet.peer)?;
        pipe.read_exact(&mut packet.nonce)?;
        pipe.read_exact(&mut packet.ciphertext)?;
        if packet.peer[0] != 4 || pipe.read(&mut [0])? != 0 {
            return Err("invalid envelope".into());
        }
        Ok(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_roundtrip_and_tampering() -> Result<()> {
        let private = EphemeralPrivateKey::generate(&ECDH_P256, &SystemRandom::new())?;
        let public = private.compute_public_key()?.as_ref().try_into()?;
        let packet = Envelope::seal(&public, &TEST)?;
        let mut bytes = vec![];
        packet.write(&mut bytes)?;
        let mut decoded = Envelope::read(&bytes[..])?;
        let peer = UnparsedPublicKey::new(&ECDH_P256, decoded.peer);
        agreement::agree_ephemeral(private, &peer, |raw| -> Result<()> {
            assert!(decoded.open(raw)?.bytes().eq(&TEST));
            assert!(decoded.open(&[0; 32]).is_err());
            for i in [0, 31, 47] {
                decoded.ciphertext[i] ^= 1;
                assert!(decoded.open(raw).is_err());
                decoded.ciphertext[i] ^= 1;
            }
            decoded.nonce[0] ^= 1;
            assert!(decoded.open(raw).is_err());
            Ok(())
        })??;
        assert!(Envelope::read(&bytes[..124]).is_err());
        bytes.push(0);
        assert!(Envelope::read(&bytes[..]).is_err());
        Ok(())
    }

    #[test]
    fn invalid_public_key_refused() {
        assert!(Envelope::seal(&[0; 65], &TEST).is_err());
    }
}
