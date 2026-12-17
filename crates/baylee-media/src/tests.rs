use super::*;
use ed25519_dalek::{Signer, SigningKey};

// Public deterministic fixture, unrelated to the operator's release key.
fn key() -> SigningKey {
    SigningKey::from_bytes(&[17; 32])
}

fn sample() -> Catalog {
    Catalog {
        revision: 0x0102_0304_0506_0708,
        scenes: std::array::from_fn(|i| Scene {
            length: i as u32 + 1,
            digest: [i as u8 + 1; 32],
        }),
        artwork: vec![[9; 32], [10; 32]],
    }
}

/// Assemble the format independently of the signer. Used to check that
/// even authentic bytes still have to obey the canonical encoding.
fn body() -> Vec<u8> {
    let mut bytes = b"baylee-media\0\x01\x01\x02\x03\x04\x05\x06\x07\x08".to_vec();
    for i in 1..=8 {
        bytes.extend_from_slice(&[0, 0, 0, i]);
        bytes.extend_from_slice(&[i; 32]);
    }
    bytes.extend_from_slice(&[0, 2]);
    bytes.extend_from_slice(&[9; 32]);
    bytes.extend_from_slice(&[10; 32]);
    bytes
}

fn authenticated(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes.extend_from_slice(&key().sign(&bytes).to_bytes());
    bytes
}

fn check(bytes: &[u8]) -> Result<Catalog, Error> {
    verify(bytes, &key().verifying_key().to_bytes())
}

#[test]
fn canonical_layout_and_scene_order_are_stable() {
    let bytes = sign(&sample(), &key()).unwrap();
    assert_eq!(bytes, authenticated(body()));
    assert_eq!(bytes.len(), 440);
    let read = check(&bytes).unwrap();
    assert_eq!(read, sample());
    assert_eq!(sign(&read, &key()).unwrap(), bytes);
    assert!(read.permits(&[9; 32]) && read.permits(&[10; 32]));
    assert!(!read.permits(&[8; 32]) && !read.permits(&[11; 32]));
    let mut ordered = Vec::new();
    for tavern in [false, true] {
        for mobile in [false, true] {
            for hevc in [false, true] {
                ordered.push(read.scene(tavern, hevc, mobile));
            }
        }
    }
    assert_eq!(ordered, read.scenes);
}

#[test]
fn empty_and_full_lists_are_valid_and_larger_inputs_are_bounded() {
    let mut catalog = sample();
    catalog.artwork.clear();
    catalog.scenes[7].length = MAX_SCENE;
    let empty = sign(&catalog, &key()).unwrap();
    assert_eq!(empty.len(), 376);
    assert_eq!(check(&empty).unwrap(), catalog);

    for i in 1..=8192_u32 {
        let mut item = [0; 32];
        item[..4].copy_from_slice(&i.to_be_bytes());
        catalog.artwork.push(item);
    }
    let mut full = sign(&catalog, &key()).unwrap();
    assert_eq!(full.len(), MAX_SIGNED_BYTES);
    assert_eq!(MAX_SIGNED_BYTES, 262_520);
    assert_eq!(check(&full).unwrap(), catalog);
    full.push(0);
    assert_eq!(check(&full), Err(Error::Format));
    catalog.artwork.push([255; 32]);
    assert_eq!(sign(&catalog, &key()), Err(Error::Artwork));
}

#[test]
fn every_field_is_authenticated_and_weak_keys_are_refused() {
    let bytes = sign(&sample(), &key()).unwrap();
    let other = SigningKey::from_bytes(&[18; 32]).verifying_key();
    assert_eq!(verify(&bytes, &other.to_bytes()), Err(Error::Signature));
    for position in [14, 22, 26, 309, 310, 312, 375, 376, 439] {
        let mut changed = bytes.clone();
        changed[position] ^= 1;
        assert_eq!(check(&changed), Err(Error::Signature));
    }
    // Both points are the identity and the scalar is zero. These inputs
    // are refused by strict Ed25519 verification.
    let mut identity = [0; 32];
    identity[0] = 1;
    let mut weak = body();
    weak.extend_from_slice(&identity);
    weak.extend_from_slice(&[0; 32]);
    assert_eq!(verify(&weak, &identity), Err(Error::Signature));
}

#[test]
fn signed_but_malformed_data_is_rejected() {
    for (offset, value, error) in [
        (0, b'x', Error::Format), // different domain
        (13, 2, Error::Format),   // unsupported version
        (22, 3, Error::Scene),    // too big
        (25, 0, Error::Scene),    // zero size
        (311, 3, Error::Format),  // count exceeds payload
        (311, 1, Error::Format),  // trailing digest
    ] {
        let mut input = body();
        input[offset] = value;
        assert_eq!(check(&authenticated(input)), Err(error));
    }
    let mut input = body();
    input.push(0);
    assert_eq!(check(&authenticated(input)), Err(Error::Format));
    for (range, value, error) in [
        (14..22, 0, Error::Revision),
        (26..58, 0, Error::Scene),
        (26..58, 2, Error::Scene),
        (26..58, 9, Error::Scene),
        (312..344, 0, Error::Artwork),
        (312..344, 10, Error::Artwork),
        (312..344, 11, Error::Artwork),
    ] {
        let mut input = body();
        input[range].fill(value);
        assert_eq!(check(&authenticated(input)), Err(error));
    }
}

#[test]
fn signer_does_not_normalise_invalid_data() {
    let mut catalog = sample();
    catalog.artwork.reverse();
    assert_eq!(sign(&catalog, &key()), Err(Error::Artwork));
    catalog.artwork.clear();
    catalog.revision = 0;
    assert_eq!(sign(&catalog, &key()), Err(Error::Revision));
    catalog.revision = u64::MAX;
    catalog.scenes[3].digest = [1; 32];
    assert_eq!(sign(&catalog, &key()), Err(Error::Scene));
}

#[test]
fn sha256_and_hex_match_standard_values() {
    let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(hex(&digest(b"abc")), expected);
    assert_eq!(from_hex(expected), Ok(digest(b"abc")));
    assert_eq!(from_hex(&expected.to_ascii_uppercase()), Ok(digest(b"abc")));
    assert_eq!(hex(&[0, 15, 16, 255]), "000f10ff");
    assert_eq!(from_hex::<0>(""), Ok([]));
    for text in ["", "f", "fff", " g", "gg", "é", " 1", "1\n"] {
        assert_eq!(from_hex::<1>(text), Err(Error::Hex));
    }
}
