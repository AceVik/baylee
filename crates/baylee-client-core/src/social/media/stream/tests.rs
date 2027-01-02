use super::*;
use crate::social::{
    Body,
    media::{Kind, Transfer},
};

fn example(input: &[u8]) -> (Sealed, Media) {
    let sealed = Sealed::seal(
        Description {
            what: Kind::Picture,
            width: 4,
            height: 3,
            ms: 0,
            frames: 1,
            preview: vec![0; 36],
        },
        u32::try_from(input.len()).unwrap(),
        input,
        &std::array::from_fn(|i| u8::try_from(i).unwrap()),
    )
    .unwrap();
    let media = sealed.stored(receipt()).unwrap();
    (sealed, media)
}

fn receipt() -> api::Stored {
    api::Stored {
        id: [1, 2, 3, 4, 5, 6, 0x70, 0, 0x80, 0, 0, 0, 0, 0, 0, 1],
        expires: 1,
    }
}

#[test]
fn vector_and_padding_boundaries() {
    let (sealed, file) = example(b"abc");
    assert_eq!(sealed.bytes.len(), 65571);
    assert_eq!(&**file.open(sealed.bytes.as_slice()).unwrap(), b"abc");
    assert_eq!(
        sealed.upload.sha256,
        [
            63, 141, 17, 98, 243, 237, 149, 27, 101, 178, 201, 204, 164, 80, 255, 143, 212, 157,
            247, 20, 185, 34, 130, 249, 228, 132, 179, 64, 70, 104, 133, 233
        ]
    );
    for (n, expected) in [
        (0, None),
        (1, Some(65571)),
        (65536, Some(65571)),
        (65537, Some(131_123)),
        (127 * 65536, Some(8_325_123)),
        (127 * 65536 + 1, None),
        (u32::MAX, None),
    ] {
        assert_eq!(sealed_len(Kind::Picture, n), expected);
    }
    assert_eq!(sealed_len(Kind::Voice, 31 * 65536), Some(2_032_131));
    assert_eq!(sealed_len(Kind::Voice, 31 * 65536 + 1), None);
    assert_eq!(sealed_len(Kind::Video, 1023 * 65536), Some(67_059_715));
    assert_eq!(sealed_len(Kind::Video, 1023 * 65536 + 1), None);
    const { assert!(67_059_715 <= api::MAX_FILE) };
}

#[test]
fn no_partial_plaintext_for_a_short_long_swapped_or_changed_stream() {
    let (sealed, mut file) = example(&vec![1; 100_000]);
    let mut bytes = sealed.bytes;
    assert!(file.open(&bytes[..bytes.len() - 1]).is_none());
    bytes.push(0);
    assert!(file.open(bytes.as_slice()).is_none());
    bytes.pop();
    bytes[100] ^= 1;
    assert!(file.open(bytes.as_slice()).is_none());
    bytes[100] ^= 1;
    bytes[PREFIX..].rotate_left(65552);
    assert!(file.open(bytes.as_slice()).is_none());
    bytes[PREFIX..].rotate_right(65552);
    file.sha256[0] ^= 1;
    assert!(file.open(bytes.as_slice()).is_none());
    file.sha256[0] ^= 1;
    file.len -= 1;
    assert!(file.open(bytes.as_slice()).is_none());
}

#[test]
fn even_an_authenticated_non_final_block_cannot_end_a_stream() {
    let (_, file) = example(&vec![0; 65536]);
    let mut bytes = vec![0; PREFIX];
    let wrong = XChaCha20Poly1305::new((&file.key).into())
        .encrypt(
            &nonce(&[0; PREFIX], 0, false),
            Payload {
                msg: &vec![0; 65536],
                aad: &file.aad(),
            },
        )
        .unwrap();
    bytes.extend(wrong);
    assert!(file.open(bytes.as_slice()).is_none());
}

#[test]
fn fallback_bounds_and_debug() {
    let (_, file) = example(b"x");
    let mut body = file.clone().body("Picture", "caption").unwrap();
    assert_eq!(body.text, "[Picture] caption");
    assert!(!format!("{body:?}").contains("0, 1, 2"));
    assert!(!format!("{body:?}").contains("32, 33, 34"));
    let spare = 4096 - serde_json::to_vec(&body).unwrap().len();
    body.text.push_str(&"a".repeat(spare));
    assert!(body.fits_chat());
    body.text.push('a');
    assert!(!body.fits_chat());
    let mut json = serde_json::to_value(file.body("Picture", "").unwrap()).unwrap();
    assert!(
        serde_json::from_value::<Body>(json.clone())
            .unwrap()
            .media()
            .is_some()
    );
    json["attachment"]["description"]["preview"] = serde_json::json!(vec![1; 65]);
    let old: Body = serde_json::from_value(json).unwrap();
    assert!(old.media().is_none());
    assert_eq!(old.text, "[Picture]");
}

#[test]
fn a_description_says_what_kind_of_picture_it_is() {
    let picture = |width, height, frames, ms| Description {
        what: Kind::Picture,
        width,
        height,
        ms,
        frames,
        preview: vec![0; 36],
    };
    assert!(picture(4096, 3072, 1, 0).valid());
    assert!(picture(1280, 720, 2, 60).valid() && picture(1, 1, 2000, 60_000).valid());
    for wrong in [
        picture(4097, 1, 1, 0),
        picture(0, 1, 1, 0),
        picture(9, 9, 1, 40),
        picture(9, 9, 0, 0),
        picture(1281, 9, 2, 80),
        picture(9, 9, 2, 59),
        picture(9, 9, 2, 60_001),
        picture(9, 9, u32::MAX, 60_000),
    ] {
        assert!(!wrong.valid(), "{wrong:?}");
    }
}

#[test]
fn a_video_is_described_up_to_4k_and_a_minute() {
    let video = |width, height, frames, ms| Description {
        what: Kind::Video,
        width,
        height,
        ms,
        frames,
        preview: vec![0; 36],
    };
    assert!(video(3840, 2160, 1800, 60_000).valid());
    assert!(video(2160, 3840, 1, 1).valid() && video(426, 240, 31, 1000).valid());
    for wrong in [
        video(3841, 2160, 30, 1000),
        video(3840, 2161, 30, 1000),
        video(640, 31, 30, 1000),
        video(640, 360, 0, 1000),
        video(640, 360, 34, 1000),
        video(640, 360, 30, 0),
        video(640, 360, 30, 60_001),
        video(0, 0, 30, 1000),
        video(u32::MAX, 360, u32::MAX, u32::MAX),
        Description {
            preview: vec![0; 35],
            ..video(640, 360, 30, 1000)
        },
    ] {
        assert!(!wrong.valid(), "{wrong:?}");
    }
    // Larger than what Central holds ready unless it is told otherwise.
    let long = vec![7; 20 << 20];
    let sealed = Sealed::new(video(640, 360, 30, 1000), &long).unwrap();
    let file = sealed.stored(receipt()).unwrap();
    assert_eq!(**file.open(sealed.bytes.as_slice()).unwrap(), long);
}

#[test]
fn never_overrides_a_contacts_prior_choice() {
    use crate::social::media::{Pictures, Policy};
    let mut prefs = Pictures::default();
    assert!(!prefs.opens("0002", false, true));
    assert!(prefs.opens("0002", true, false));
    prefs.allowed.insert("0002".into());
    assert!(prefs.opens("0002", false, true));
    // A standing choice is for a friend.
    assert!(!prefs.opens("0002", false, false));
    assert!(!prefs.opens("0003", false, true));
    prefs.policy = Policy::Never;
    assert!(!prefs.opens("0002", false, true));
    prefs.policy = Policy::Automatic;
    assert!(prefs.opens("0003", false, false));
}

#[test]
fn only_one_live_receipt_releases_a_message() {
    let (sealed, _) = example(b"x");
    let mut transfer = Transfer::Cancelled;
    assert!(transfer.publish(&sealed, receipt()).is_none());
    transfer = Transfer::Sending(1, 1);
    assert!(transfer.publish(&sealed, receipt()).is_some());
    assert!(transfer.publish(&sealed, receipt()).is_none());
}

#[test]
fn a_foreign_id_with_our_secret_is_unavailable_and_not_retried() {
    let (sealed, file) = example(b"local");
    let mut other = receipt().id;
    other[15] = 2;
    let foreign = Sealed::new(file.description.clone(), b"other").unwrap();
    let lookup = |request: api::Download| {
        (request.id == other && request.secret.digest() == foreign.upload.access)
            .then_some(foreign.bytes.as_slice())
    };
    assert!(lookup(sealed.candidate(other).unwrap()).is_none());
    sealed.unavailable(other);
    assert!(sealed.candidate(other).is_none());
    assert!(sealed.candidate(receipt().id).is_some());
    assert!(file.open(foreign.bytes.as_slice()).is_none());
}

#[test]
fn only_an_inbox_line_can_be_reported_and_evidence_needs_consent() {
    let (_, mut file) = example(b"test");
    assert!(file.report("note".into(), None).is_none());
    file.seq = Some(4);
    assert!(file.report("  ".into(), Some(b"copy")).is_none());
    for copy in [None, Some(b"copy".as_slice())] {
        let api::Request::Report { seq, evidence, .. } = file.report("note".into(), copy).unwrap()
        else {
            panic!()
        };
        assert_eq!(seq, 4);
        let digest = copy.map(|copy| (4, <[u8; 32]>::from(Sha256::digest(copy))));
        assert_eq!(evidence.map(|e| (e.bytes, e.sha256)), digest);
    }
}
