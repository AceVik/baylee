use super::*;
use crate::patch::tests::{edit, play};
use crate::patch::{ViewDigest, ViewField, Zone, ZoneEdit, diff};
use crate::tests::{obj, view};
use baylee_core::ids::{ObjectId, PlayerId};
use proptest::prelude::*;

#[test]
fn the_frozen_113_mana_layout_reads_a_snapshot_and_subsequent_patches() {
    let mut table = view(2);
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let snapshot = with_legacy_mana(|| sender.next(&table));
    assert_eq!(reader.read(&snapshot).unwrap(), Some(&table));
    assert_eq!(ViewFrame::whole(&snapshot), Some(table.clone()));
    assert!(!reader.is_waiting());

    // A phase-only patch (no seat edits) still verifies the whole-view digest.
    table.seq += 1;
    table.phase = crate::turn::Phase::FirstMain;
    table.step = crate::turn::Step::Main;
    let phase_patch = with_legacy_mana(|| sender.next(&table));
    assert_eq!(reader.read(&phase_patch).unwrap(), Some(&table));
    assert!(!reader.is_waiting());

    table.seq += 1;
    table.seats[0].mana_pool.green = 2;
    let patch = with_legacy_mana(|| sender.next(&table));
    assert_eq!(reader.read(&patch).unwrap(), Some(&table));
    assert!(!reader.is_waiting());
}

/// A frozen version-113 worker was compiled before `ManaPoolView::until_end_of_turn`
/// existed, so its `digest` never saw or skipped that field. Under `with_legacy_mana`,
/// hashing `ManaPoolView` must match that 9-field struct bit-for-bit, and must differ
/// from the current-layout digest so `ViewReader::read` cannot silently pass on a
/// mismatched layout.
#[test]
fn frozen_113_digest_matches_struct_without_carried_mana_fields() {
    use crate::patch::digest::{digest, fingerprint};
    use crate::seats::ManaPoolView;

    #[derive(serde::Serialize)]
    struct Frozen113ManaPoolView {
        spending: baylee_core::mana::ManaSpending,
        white: u32,
        blue: u32,
        black: u32,
        red: u32,
        green: u32,
        colorless: u32,
        restricted: [u64; 6],
        #[serde(skip_serializing_if = "baylee_core::wire::left_out")]
        snow: [u32; 6],
    }

    for snow in [[0; 6], [0, 1, 0, 0, 2, 0]] {
        let modern = ManaPoolView {
            green: 2,
            snow,
            ..ManaPoolView::default()
        };
        let frozen = Frozen113ManaPoolView {
            spending: modern.spending,
            white: modern.white,
            blue: modern.blue,
            black: modern.black,
            red: modern.red,
            green: modern.green,
            colorless: modern.colorless,
            restricted: modern.restricted,
            snow: modern.snow,
        };
        assert_eq!(
            with_legacy_mana(|| fingerprint(&modern)),
            fingerprint(&frozen),
            "legacy digest must match the pre-carried-mana struct bit-for-bit"
        );
        assert_ne!(
            fingerprint(&modern),
            fingerprint(&frozen),
            "current layout shifts `written` for carried-mana fields"
        );
    }

    let table = view(2);
    assert_ne!(
        with_legacy_mana(|| digest(&table)),
        digest(&table),
        "ViewReader must run patch verification inside with_legacy_mana on legacy streams"
    );
}

/// View 115's `PublicObject::does_not_untap` is the first object field a
/// frozen version-113 worker does not have. On its layout the field is
/// neither written nor read nor hashed: the object is a byte shorter for it, as
/// that worker writes it, it reads back as `false`, and a stream of such
/// objects reads through a snapshot and patches.
#[test]
fn the_frozen_113_layout_has_no_untap_hold_on_its_objects() {
    use crate::patch::digest::fingerprint;

    let mut held = obj(7, 1);
    held.does_not_untap = true;
    let modern = baylee_core::wire::encode(&held);
    let legacy = with_legacy_mana(|| baylee_core::wire::encode(&held));
    assert_eq!(
        modern.len(),
        legacy.len() + 2,
        "the flag and the marks of view 118 are a byte each, and only there"
    );
    let read: crate::PublicObject =
        with_legacy_mana(|| baylee_core::wire::decode(&legacy)).expect("the old layout reads");
    assert_eq!(
        read,
        obj(7, 1),
        "absent on the old layout reads as not held"
    );
    assert!(
        baylee_core::wire::decode::<crate::PublicObject>(&legacy).is_err(),
        "the current layout does not read the old one silently"
    );

    // The worker's digest never saw the field, held or not.
    assert_eq!(
        with_legacy_mana(|| fingerprint(&held)),
        with_legacy_mana(|| fingerprint(&obj(7, 1)))
    );
    assert_ne!(fingerprint(&held), fingerprint(&obj(7, 1)));

    let mut table = view(2);
    table.battlefield.push(obj(7, 1));
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let snapshot = with_legacy_mana(|| sender.next(&table));
    assert_eq!(reader.read(&snapshot).unwrap(), Some(&table));
    table.seq += 1;
    table.battlefield[0].status = crate::ObjectStatus::TAPPED;
    table.battlefield.push(obj(8, 0));
    let patch = with_legacy_mana(|| sender.next(&table));
    assert_eq!(reader.read(&patch).unwrap(), Some(&table));
    assert!(!reader.is_waiting());
}

/// What the build before the marks made of `obj(7, 1)` on the frozen layout.
const OBJECT_113: u64 = 0x77c7_50c4_99cc_abf3;

/// View 118's `PublicObject::marks` is one number on the current layout, and
/// the frozen version-113 layout has none: a permanent that carries some is
/// written there like one without, reads back as such, and its digest never
/// sees them.
#[test]
fn the_frozen_113_layout_has_no_marks_on_its_objects() {
    use crate::patch::digest::fingerprint;
    use crate::{PermanentMark, PermanentMarks};

    let plain = obj(7, 1);
    let mut marked = plain.clone();
    marked.marks = PermanentMarks::NONE
        .with(PermanentMark::Monstrous)
        .with(PermanentMark::Harnessed);
    let modern = baylee_core::wire::encode(&marked);
    let read: crate::PublicObject = baylee_core::wire::decode(&modern).expect("the marks read");
    assert_eq!(read, marked);
    assert_eq!(
        read.marks.iter().collect::<Vec<_>>(),
        [PermanentMark::Monstrous, PermanentMark::Harnessed]
    );
    // No mark is written out in JSON, as no other default is.
    let json = |object: &crate::PublicObject| serde_json::to_string(object).unwrap();
    assert!(json(&marked).contains("\"marks\":17"));
    assert!(!json(&plain).contains("marks"));

    let legacy = with_legacy_mana(|| baylee_core::wire::encode(&marked));
    assert_eq!(
        legacy,
        with_legacy_mana(|| baylee_core::wire::encode(&plain))
    );
    let read: crate::PublicObject =
        with_legacy_mana(|| baylee_core::wire::decode(&legacy)).expect("the old layout reads");
    assert_eq!(read, plain, "absent on the old layout reads as none");
    assert_eq!(
        with_legacy_mana(|| fingerprint(&marked)),
        with_legacy_mana(|| fingerprint(&plain))
    );
    // The two could agree and both be wrong: the digest counts a field left out.
    assert_eq!(with_legacy_mana(|| fingerprint(&plain)), OBJECT_113);
    assert_ne!(fingerprint(&marked), fingerprint(&plain));

    // They come and go in a patch.
    let mut table = view(2);
    table.battlefield.push(plain);
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
    for marks in [marked.marks, PermanentMarks::NONE] {
        table.seq += 1;
        table.battlefield[0].marks = marks;
        assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
    }
}

/// View 118's `SeatView::experience` and `SeatView::named_counters` are not in
/// the frozen version-113 layout: a seat that holds some is written there like
/// one without, reads back with none, and its digest never sees them.
#[test]
fn the_frozen_113_layout_has_no_experience_on_its_seats() {
    use crate::patch::digest::fingerprint;

    let plain = view(2).seats[0].clone();
    let mut held = plain.clone();
    held.experience = 3;
    held.named_counters = vec![crate::CounterEntry {
        kind: crate::CounterKind::Custom(214),
        count: 1,
    }];
    let modern = baylee_core::wire::encode(&held);
    let read: crate::SeatView = baylee_core::wire::decode(&modern).expect("the count reads");
    assert_eq!(read, held);
    let legacy = with_legacy_mana(|| baylee_core::wire::encode(&held));
    assert_eq!(
        legacy,
        with_legacy_mana(|| baylee_core::wire::encode(&plain))
    );
    let read: crate::SeatView =
        with_legacy_mana(|| baylee_core::wire::decode(&legacy)).expect("the old layout reads");
    assert_eq!(read, plain, "absent on the old layout reads as none");
    assert_eq!(
        with_legacy_mana(|| fingerprint(&held)),
        with_legacy_mana(|| fingerprint(&plain))
    );
    assert_ne!(fingerprint(&held), fingerprint(&plain));

    // On the current layout the count travels in a patch like any other.
    let mut table = view(2);
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
    table.seq += 1;
    table.seats[1].experience = 2;
    table.seats[1].named_counters = held.named_counters;
    assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
}

/// The snapshot of `view(2)` on the frozen layout, its length and FNV-1a sum,
/// as the build before the Ring's fields wrote it.
const SNAPSHOT_113: (usize, u64) = (134, 0x9723_a838_a24f_bdbf);
/// The patch after it, with its digest.
const PATCH_113: &[u8] = &[
    1, 0, 1, 2, 0, 0, 1, 1, 74, 0, 0, 0, 0, 7, 0, 93, 0, 0, 0, 1, 2, 4, 8, 16, 32, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 219, 160, 251, 223, 229, 132, 182, 210, 31,
];

/// Neither the Ring nor the dungeons of view 118 are on the frozen
/// version-113 layout: a seat that has them is written there like one that
/// has not, which is byte for byte what a seat was before the fields existed.
#[test]
fn the_frozen_113_layout_has_no_ring_and_no_dungeons_on_its_seats() {
    use crate::patch::digest::fingerprint;

    let plain = view(2).seats[0].clone();
    let mut held = plain.clone();
    held.ring_temptations = 5;
    held.ring_bearer = Some(ObjectId::new(7, 3));
    held.dungeons_completed = 2;
    assert_eq!((plain.ring_level(), held.ring_level()), (0, 4));
    let modern = baylee_core::wire::encode(&held);
    let read: crate::SeatView = baylee_core::wire::decode(&modern).expect("the fields read");
    assert_eq!(read, held);

    let legacy = with_legacy_mana(|| baylee_core::wire::encode(&held));
    assert_eq!(
        legacy,
        with_legacy_mana(|| baylee_core::wire::encode(&plain))
    );
    let read: crate::SeatView =
        with_legacy_mana(|| baylee_core::wire::decode(&legacy)).expect("the old layout reads");
    assert_eq!(read, plain, "absent on the old layout reads as none");
    assert_eq!(
        with_legacy_mana(|| fingerprint(&held)),
        with_legacy_mana(|| fingerprint(&plain))
    );
    assert_ne!(fingerprint(&held), fingerprint(&plain));

    // Whole frames, held to what the build before these fields wrote: a
    // snapshot by its length and sum, and a patch by its bytes, its digest of
    // the whole view among them.
    let mut table = view(2);
    table.seats[0] = held;
    let mut sender = ViewSender::default();
    let snapshot = with_legacy_mana(|| sender.next(&table));
    let sum = snapshot
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |sum, byte| {
            (sum ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
        });
    assert_eq!((snapshot.len(), sum), SNAPSHOT_113);
    table.seq += 1;
    table.seats[1].life -= 3;
    table.seats[1].ring_temptations = 1;
    assert_eq!(with_legacy_mana(|| sender.next(&table)), PATCH_113);

    // On the current layout they travel in a patch like any other number,
    // and a bearer that leaves is taken back by one.
    let mut table = view(2);
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
    for bearer in [Some(ObjectId::new(7, 3)), None] {
        table.seq += 1;
        table.seats[1].ring_temptations += 1;
        table.seats[1].ring_bearer = bearer;
        assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
    }
}

/// View 116's `ManaPoolView::colorless_first` is not on the frozen
/// version-113 layout either: the current layout carries it both ways, the
/// old one writes a pool that says it exactly as one that does not, reads it
/// back as `false`, and its digest never sees it, so a Tower worker's stream
/// reads on.
#[test]
fn the_frozen_113_layout_has_no_colorless_first_on_its_pools() {
    use crate::patch::digest::fingerprint;
    use crate::seats::ManaPoolView;

    let plain = ManaPoolView {
        colorless: 2,
        green: 1,
        ..ManaPoolView::default()
    };
    let table = ManaPoolView {
        colorless_first: true,
        ..plain
    };
    let modern = baylee_core::wire::encode(&table);
    let legacy = with_legacy_mana(|| baylee_core::wire::encode(&table));
    assert_eq!(
        baylee_core::wire::decode::<ManaPoolView>(&modern).expect("the current layout reads"),
        table
    );
    assert_ne!(modern, baylee_core::wire::encode(&plain));
    assert_eq!(
        legacy,
        with_legacy_mana(|| baylee_core::wire::encode(&plain))
    );
    let read: ManaPoolView =
        with_legacy_mana(|| baylee_core::wire::decode(&legacy)).expect("the old layout reads");
    assert_eq!(
        read, plain,
        "absent on the old layout reads as the old order"
    );
    assert_eq!(
        with_legacy_mana(|| fingerprint(&table)),
        with_legacy_mana(|| fingerprint(&plain))
    );
    assert_ne!(fingerprint(&table), fingerprint(&plain));

    let mut view = view(2);
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let snapshot = with_legacy_mana(|| sender.next(&view));
    assert_eq!(reader.read(&snapshot).unwrap(), Some(&view));
    view.seq += 1;
    view.seats[0].mana_pool = plain;
    let patch = with_legacy_mana(|| sender.next(&view));
    assert_eq!(reader.read(&patch).unwrap(), Some(&view));
    assert!(!reader.is_waiting());
}

fn told(sender: &mut ViewSender, reader: &mut ViewReader, view: &PlayerView) {
    let frame = sender.next(view);
    let got = reader.read(&frame).expect("a frame reads").cloned();
    assert_eq!(got.as_ref(), Some(view));
}

#[test]
fn a_stream_opens_whole_and_goes_on_in_patches() {
    let mut sender = ViewSender::default();
    let mut table = view(2);
    let first = sender.next(&table);
    assert!(matches!(
        ViewFrame::decode(&first),
        Ok(ViewFrame::Snapshot(_))
    ));
    table.seq += 1;
    table.battlefield.push(obj(1, 0));
    let second = sender.next(&table);
    assert!(matches!(
        ViewFrame::decode(&second),
        Ok(ViewFrame::Patch(_))
    ));
    assert!(second.len() < first.len());
}

/// What is written and what is read are two types, so the two are held to
/// one encoding here.
#[test]
fn what_a_sender_writes_is_what_a_frame_reads() {
    let mut table = view(2);
    table.hand.clear();
    let frame = ViewFrame::Snapshot(Box::new(table.clone()));
    assert_eq!(
        ViewFrame::decode(&ViewFrame::snapshot_of(&table)),
        Ok(frame)
    );
    let mut next = table.clone();
    next.turn += 1;
    let patch = diff(&table, &next);
    let wire = Written::Patch(&patch).encode();
    assert_eq!(
        ViewFrame::decode(&wire),
        Ok(ViewFrame::Patch(Box::new(patch)))
    );
    assert_eq!(ViewFrame::whole(&ViewFrame::snapshot_of(&next)), Some(next));
    assert_eq!(ViewFrame::whole(&wire), None, "a patch is no whole view");
    assert_eq!(ViewFrame::whole(b"not a frame"), None);
}

#[test]
fn a_sender_that_forgot_goes_whole() {
    let mut sender = ViewSender::default();
    let table = view(2);
    sender.next(&table);
    sender.forget();
    assert!(matches!(
        ViewFrame::decode(&sender.next(&table)),
        Ok(ViewFrame::Snapshot(_))
    ));
}

/// A patch between two seats' views would be one seat's cards in the other's
/// frame, so a sender handed another seat's view tells it whole.
#[test]
fn a_sender_never_patches_across_seats() {
    let mut sender = ViewSender::default();
    let mine = view(2);
    let mut theirs = view(2);
    theirs.seat = PlayerId::new(1);
    sender.next(&mine);
    assert!(matches!(
        ViewFrame::decode(&sender.next(&theirs)),
        Ok(ViewFrame::Snapshot(_))
    ));
}

#[test]
fn a_snapshot_is_where_the_next_patch_starts_from() {
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let mut table = view(2);
    told(&mut sender, &mut reader, &table);
    table.seq += 5;
    table.life_of_seat_zero(12);
    let whole = sender.snapshot(&table);
    assert_eq!(reader.read(&whole).expect("a snapshot reads"), Some(&table));
    table.seq += 1;
    table.turn += 1;
    told(&mut sender, &mut reader, &table);
}

impl PlayerView {
    fn life_of_seat_zero(&mut self, life: i32) {
        self.seats[0].life = life;
    }
}

#[test]
fn a_lost_frame_is_a_gap_and_a_snapshot_mends_it() {
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let mut table = view(2);
    told(&mut sender, &mut reader, &table);
    table.seq += 1;
    table.turn += 1;
    let _lost = sender.next(&table);
    table.seq += 1;
    table.turn += 1;
    let after = sender.next(&table);
    assert!(matches!(
        reader.read(&after),
        Err(ViewLost::Patch(PatchError::Gap { .. }))
    ));
    assert_eq!(
        reader.view().map(|held| held.turn),
        Some(1),
        "the view held stays"
    );

    table.seq += 1;
    assert_eq!(
        reader.read(&sender.next(&table)),
        Ok(None),
        "asked once: what comes meanwhile is passed over"
    );
    let whole = sender.snapshot(&table);
    assert_eq!(reader.read(&whole).expect("a snapshot reads"), Some(&table));
    table.seq += 1;
    table.turn += 1;
    told(&mut sender, &mut reader, &table);
}

#[test]
fn a_patch_with_no_view_asks_once() {
    let mut sender = ViewSender::default();
    let table = view(2);
    sender.next(&table);
    let mut next = table.clone();
    next.seq += 1;
    let patch = sender.next(&next);
    let mut reader = ViewReader::default();
    assert_eq!(reader.read(&patch), Err(ViewLost::NoBase));
    assert_eq!(reader.read(&patch), Ok(None));
}

#[test]
fn bytes_that_do_not_read_ask_once_and_change_nothing() {
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let table = view(2);
    told(&mut sender, &mut reader, &table);
    assert!(matches!(
        reader.read(b"\xff not a frame"),
        Err(ViewLost::Unreadable(_))
    ));
    assert_eq!(reader.read(b"\xff not a frame"), Ok(None));
    assert_eq!(reader.view(), Some(&table));
}

#[test]
fn empty_bytes_are_a_frame_with_no_view_in_it() {
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    assert_eq!(reader.read(&[]), Ok(None), "nothing held yet");
    let table = view(2);
    told(&mut sender, &mut reader, &table);
    assert_eq!(reader.read(&[]), Ok(Some(&table)));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Any frames lost, in any stream: a reader is either on the sender's view
    /// or knows it is not, and a snapshot always brings it back.
    #[test]
    fn a_reader_is_never_silently_wrong(
        steps in proptest::collection::vec(
            (proptest::collection::vec(edit(), 0..4), any::<bool>()),
            1..32,
        ),
    ) {
        let mut sender = ViewSender::default();
        let mut reader = ViewReader::default();
        let mut table = view(3);
        told(&mut sender, &mut reader, &table);
        let mut asked = false;
        for (edits, lost) in steps {
            for edit in &edits {
                play(&mut table, edit);
            }
            table.seq += 1;
            let frame = sender.next(&table);
            if lost {
                continue;
            }
            match reader.read(&frame) {
                Ok(Some(view)) => prop_assert_eq!(view, &table),
                Ok(None) => prop_assert!(asked, "passed over without having asked"),
                Err(_) => {
                    prop_assert!(!asked, "asked twice");
                    asked = true;
                }
            }
        }
        let whole = sender.snapshot(&table);
        prop_assert_eq!(reader.read(&whole).expect("a snapshot reads"), Some(&table));
    }

    /// Whatever comes down a socket: bytes, damaged frames, frames for another
    /// stream, in any order. A reader answers, and never panics.
    #[test]
    fn no_bytes_take_a_reader_down(
        chunks in proptest::collection::vec(
            proptest::collection::vec(any::<u8>(), 0..64),
            0..16,
        ),
        damage in proptest::collection::vec((any::<usize>(), any::<u8>()), 0..8),
    ) {
        let mut sender = ViewSender::default();
        let mut reader = ViewReader::default();
        let mut table = view(2);
        table.battlefield = (1..=6).map(|id| obj(id, 0)).collect();
        let first = sender.next(&table);
        let _ = reader.read(&first);
        for chunk in &chunks {
            let _ = reader.read(chunk);
        }
        table.seq += 1;
        table.battlefield.pop();
        let mut frame = sender.next(&table);
        for (at, byte) in damage {
            let at = at % frame.len();
            frame[at] = byte;
        }
        let _ = reader.read(&frame);
    }
}

#[test]
fn a_class_level_change_survives_the_binary_view_stream() {
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    let mut table = view(2);
    let mut class = obj(1, 0);
    class.class_level = Some(1);
    table.battlefield.push(class);
    told(&mut sender, &mut reader, &table);

    table.seq += 1;
    table.battlefield[0].class_level = Some(2);
    told(&mut sender, &mut reader, &table);
}

/// A frame's bytes, written out. Postcard names nothing, so a field moved or a
/// variant put in the middle still reads on both ends of one build and only
/// means something else: this is where it shows. A change here goes with
/// `VIEW_VERSION`.
#[test]
fn a_frames_bytes_are_pinned() {
    let frame = ViewFrame::Patch(Box::new(ViewPatch {
        seat: PlayerId::new(1),
        base: 300,
        seq: 301,
        zones: vec![(
            Zone::Graveyard(1),
            ZoneEdit {
                removed: vec![ObjectId::new(7, 0)],
                upserts: Vec::new(),
                order: None,
            },
        )],
        hand: None,
        seats: Vec::new(),
        fields: vec![ViewField::Turn(9)],
        digest: ViewDigest(0x0102),
    }));
    let bytes = wire::encode(&frame);
    assert_eq!(
        bytes,
        [
            0x01, 0x01, 0xac, 0x02, 0xad, 0x02, 0x01, 0x02, 0x01, 0x01, 0x07, 0x00, 0x00, 0x00,
            0x00, 0x01, 0x07, 0x09, 0x82, 0x02,
        ],
        "{bytes:02x?}"
    );
    assert_eq!(ViewFrame::decode(&bytes), Ok(frame));
}
