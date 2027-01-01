use super::*;
use baylee_cards_pool as _;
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
        planes: Vec::new(),
        stickers: Vec::new(),
    }
}

#[test]
fn stickers_require_a_separate_signature_and_bounded_inventory() {
    let item = |id: u32, n: u8, len: u32| {
        format!(
            "{id}\tSpring\tBloom\tflower blossom\t{n}\t{len}\t{}",
            hex(&[222; 32])
        )
    };
    let mut catalog = baseline().clone();
    catalog.stickers = Sticker::parse(&item(1, 72, 4_000_000)).unwrap();
    let mut bytes = sign(&catalog, &key()).unwrap();
    let public = key().verifying_key().to_bytes();
    assert_eq!(verify(&bytes, &public).unwrap(), catalog);
    assert!(catalog.legacy().stickers.is_empty());
    assert!(catalog.without_stickers().stickers.is_empty());
    bytes[DOMAIN.len()] = 2;
    assert!(verify(&bytes, &public).is_err());
    for bad in [
        item(0, 1, 1),
        item(u32::MAX, 1, 1),
        item(1, 0, 1),
        item(1, 73, 1),
        item(1, 1, 0),
        item(1, 1, 4_000_001),
        item(1, 1, 1).replace("Bloom", &"a".repeat(49)),
        item(1, 1, 1).replace("Spring", &"a".repeat(33)),
        item(1, 1, 1).replace("flower blossom", &"a".repeat(193)),
        format!("{}\n{}", item(1, 1, 1), item(1, 1, 1)),
    ] {
        assert!(Sticker::parse(&bad).is_err());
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
    assert_eq!(full.len(), V1_MAX);
    assert_eq!(V1_MAX, 262_520);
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
        (13, 3, Error::Format),   // unsupported version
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

#[test]
fn each_registered_plane_has_just_its_own_world() {
    use baylee_core::types::TypeSet;
    use std::collections::BTreeMap;

    // The planar deck skips partial cards. A painting still belongs to
    // such a card, so compare against the entire registered pool.
    let cards = baylee_cards::registered()
        .filter(|card| card.faces[0].types.contains(TypeSet::PLANE))
        .map(|card| (card.oracle_id, card.faces[0].name))
        .collect::<BTreeMap<_, _>>();
    let worlds = baseline()
        .planes
        .iter()
        .map(|world| (world.oracle.as_str(), world.name.as_str()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(cards.len(), 40);
    assert_eq!(worlds, cards);
    for def in baylee_cards::planes() {
        assert_eq!(
            baseline().plane(def.oracle_id).unwrap().name,
            def.faces[0].name
        );
    }
    assert!(baseline().plane("missing").is_none());
}

fn world(id: u16) -> Plane {
    Plane {
        name: format!("{id:064}"),
        oracle: format!("15b979de-c8ee-4664-9ca7-{id:012}"),
        files: std::array::from_fn(|i| Scene {
            length: Rendition::ALL[i].limit(),
            digest: digest(format!("{id}-{i}").as_bytes()),
        }),
    }
}

#[test]
fn the_signed_plane_table_is_bounded_and_authenticated() {
    let mut catalog = sample();
    catalog.planes.push(world(1));
    let mut encoded = body();
    encoded[13] = 2;
    encoded.push(1);
    let plane = &catalog.planes[0];
    encoded.extend(plane.oracle.as_bytes());
    encoded.push(64);
    encoded.extend(plane.name.as_bytes());
    for (slot, file) in Rendition::ALL.into_iter().zip(plane.files) {
        assert!(!catalog.permits(&file.digest));
        assert_eq!(file, plane.file(slot));
        encoded.extend(file.length.to_be_bytes());
        encoded.extend(file.digest);
    }
    let mut bytes = authenticated(encoded.clone());
    assert_eq!(sign(&catalog, &key()).unwrap(), bytes);
    assert_eq!(check(&bytes).unwrap(), catalog);
    bytes[body().len() + 1] ^= 1;
    assert_eq!(check(&bytes), Err(Error::Signature));
    for (offset, byte) in [
        (0, 0),
        (0, 129),
        (1, b'/'),
        (37, 0),
        (37, 65),
        (38, b'\n'),
        (102, 1),
    ] {
        let mut bad = encoded.clone();
        bad[body().len() + offset] = byte;
        assert!(check(&authenticated(bad)).is_err());
    }
    encoded.pop();
    assert_eq!(check(&authenticated(encoded)), Err(Error::Format));
    catalog.planes = (1..=128).map(world).collect();
    catalog.artwork = (1..=8192_u32).map(|i| digest(&i.to_be_bytes())).collect();
    catalog.artwork.sort_unstable();
    let full = sign(&catalog, &key()).unwrap();
    assert_eq!(full.len(), V1_MAX + planes::MAX_BYTES);
    assert_eq!(full.len(), 303_097);
    assert_eq!(check(&full).unwrap(), catalog);
    catalog.stickers = (1..=256)
        .map(|id| Sticker {
            id,
            pack: "p".repeat(32),
            word: "w".repeat(48),
            tags: "t".repeat(192),
            frames: 72,
            file: Scene {
                length: 4_000_000,
                digest: digest(format!("sticker {id}").as_bytes()),
            },
        })
        .collect();
    let full = sign(&catalog, &key()).unwrap();
    assert_eq!(full.len(), MAX_SIGNED_BYTES);
    assert_eq!(full.len(), 383_995);
    assert_eq!(check(&full).unwrap(), catalog);
    catalog.stickers.push(catalog.stickers[0].clone());
    assert_eq!(sign(&catalog, &key()), Err(Error::Sticker));
    catalog.stickers.clear();
    catalog.planes.push(world(129));
    assert_eq!(sign(&catalog, &key()), Err(Error::Plane));
}

#[test]
fn each_plane_slot_has_an_exact_rectangle_and_byte_limit() {
    use Rendition::{Av1, Hevc, Poster, SmallAv1, SmallHevc, SmallPoster};
    let desktop = (1920, 1080);
    let phone = (1280, 720);
    assert_eq!(
        Rendition::ALL.map(|slot| (slot, slot.dimensions(), slot.limit())),
        [
            (Poster, desktop, 400_000),
            (Av1, desktop, 4_000_000),
            (Hevc, desktop, 5_000_000),
            (SmallPoster, phone, 150_000),
            (SmallAv1, phone, 1_000_000),
            (SmallHevc, phone, 1_500_000),
        ]
    );
}

#[test]
fn ambiguous_or_oversized_plane_files_are_refused() {
    let mut catalog = sample();
    catalog.planes = vec![world(1), world(2)];
    for i in 0..6 {
        let mut bad = catalog.clone();
        bad.planes[1].files[i].length += 1;
        assert_eq!(bad.validate(), Err(Error::Plane));
        bad.planes[1].files[i].length = 0;
        assert_eq!(bad.validate(), Err(Error::Plane));
    }
    for hash in [
        [0; 32],
        catalog.scenes[0].digest,
        catalog.artwork[0],
        catalog.planes[0].files[5].digest,
    ] {
        let mut bad = catalog.clone();
        bad.planes[1].files[0].digest = hash;
        assert_eq!(bad.validate(), Err(Error::Plane));
    }
    catalog.planes.reverse();
    assert_eq!(catalog.validate(), Err(Error::Plane));
    let source = include_str!("../../../media/planes.tsv");
    let line = source.lines().next().unwrap();
    for text in [
        String::new(),
        format!("{line}\n{line}"),
        format!("{line}\tx"),
        line.to_uppercase(),
        line.replace('\t', " "),
    ] {
        assert!(Plane::parse(&text).is_err());
    }
}

#[test]
fn the_whole_file_must_match_before_decoding() {
    let mut file = Scene {
        length: 4,
        digest: digest(b"safe"),
    };
    assert!(file.matches(b"safe"));
    assert!(!file.matches(b"SAFE"));
    assert!(!file.matches(b"safe!"));
    file.length += 1;
    assert!(!file.matches(b"safe"));
    let stem = hex(&file.digest);
    assert_eq!(Rendition::SmallHevc.file_name(file), format!("{stem}.mp4"));
    assert_eq!(
        Rendition::SmallPoster.file_name(file),
        format!("{stem}.avif")
    );
}
