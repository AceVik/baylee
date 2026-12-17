use super::*;
use crate::layout::{Arrangement, LaneKind, PileKind, Seat};
use baylee_core::ids::PlayerId;

fn seats(n: u8) -> Vec<Seat> {
    (0..n).map(|i| Seat::alone(PlayerId::new(i))).collect()
}

fn ring(n: u8, aspect: f32) -> TableLayout {
    TableLayout::arranged(&seats(n), aspect, Arrangement::Ring, None)
}

/// Where the board's similarity takes a point of the ring's board: about
/// the ring's footprint centre, turned counter-clockwise by `turn`, sized
/// by `k`, to the placed footprint centre.
fn carried(base: &SeatSlot, placed: &SeatSlot, turn: f32, k: f32, p: Vec2) -> Vec2 {
    placed.footprint_center() + Vec2::from_angle(turn).rotate(p - base.footprint_center()) * k
}

fn near(a: Vec2, b: Vec2) -> bool {
    a.abs_diff_eq(b, 2e-3)
}

/// The first switch changes nothing: the free arm seats the ring, and laid
/// with nothing placed — or with every board taken and put back, a rank
/// each — it is the ring bit for bit, at every seat count.
#[test]
fn the_free_table_starts_as_the_ring() {
    for n in 2..=8_u8 {
        for aspect in [1.4_f32, 2.0, 2.6] {
            let ring = ring(n, aspect);
            assert_eq!(
                TableLayout::arranged(&seats(n), aspect, Arrangement::Free, None),
                ring,
                "{n} seats at {aspect}"
            );
            assert_eq!(lay(&ring, &[None; MAX_SEATS]), ring);
            let mut taken = [None; MAX_SEATS];
            for i in 0..usize::from(n) {
                to_top(&mut taken, i);
            }
            assert!(taken.iter().flatten().all(|p| p.untouched() && p.rank > 0));
            assert_eq!(lay(&ring, &taken), ring, "{n} seats at {aspect}, ranked");
            assert!(raises(&ring, &taken).iter().all(|r| *r == 0.0), "{n} seats");
        }
    }
}

/// A placed board is one rigid piece, sized: every lane, every pile, its
/// ledge (where its plate and steps are written) and a fan off a pile are
/// the ring's carried by one similarity about its footprint centre, and
/// the card size inside it is the ring's times its scale.
#[test]
fn a_placed_board_is_carried_rigidly() {
    let base = ring(4, 2.0);
    let felt = base.extent().expect("seats");
    for (index, turn, k, shift) in [
        (0_usize, 0.0_f32, 1.0_f32, Vec2::new(0.08, 0.05)),
        (1, 37_f32.to_radians(), 1.3, Vec2::new(0.1, 0.0)),
        (2, -120_f32.to_radians(), 0.6, Vec2::new(0.02, -0.12)),
        (3, 90_f32.to_radians(), 2.0, Vec2::ZERO),
    ] {
        let placed = Placed::new(shift, turn, k, 1);
        // What was kept, in its whole units.
        let (shift, turn, k) = (placed.shift(), placed.turn(), placed.scale());
        let mut boards = [None; MAX_SEATS];
        boards[index] = Some(placed);
        let laid = lay(&base, &boards);
        let (from, to) = (&base.slots[index], &laid.slots[index]);
        // Untouched boards stay exactly where they were.
        for (i, (a, b)) in base.slots.iter().zip(&laid.slots).enumerate() {
            if i != index {
                assert_eq!(a, b);
            }
        }
        let size = felt.1 - felt.0;
        assert!(near(
            to.footprint_center(),
            (from.footprint_center() + shift * size).clamp(felt.0, felt.1)
        ));
        assert!((to.scale - from.scale * k).abs() < 1e-5);
        let map = |p: Vec2| carried(from, to, turn, k, p);
        for lane in LaneKind::ALL {
            assert!(
                near(to.lane_center(lane), map(from.lane_center(lane))),
                "{lane:?}"
            );
            assert!((to.lane_height() - from.lane_height() * k).abs() < 1e-4);
        }
        for pile in PileKind::ALL {
            assert!(
                near(to.pile_center(pile), map(from.pile_center(pile))),
                "{pile:?}"
            );
            let (a, b) = (
                from.fan_pose(pile, 2, 4, false),
                to.fan_pose(pile, 2, 4, false),
            );
            assert!(near(b.at, map(a.at)), "fan off {pile:?}");
        }
        for (a, b) in from.ledge_corners().iter().zip(to.ledge_corners()) {
            assert!(near(b, map(*a)), "ledge");
        }
        for (a, b) in outline(from).iter().zip(outline(to)) {
            assert!(near(b, map(*a)), "outline");
        }
        assert!(
            (to.battlefield_card_scale() - from.battlefield_card_scale()).abs() < 1e-5,
            "a card is the ring's card drawn at the board's scale"
        );
    }
}

/// However far a board is pushed, its middle stays on the felt the ring
/// lays: nothing is lost off the table, and a file written for a wider
/// window reads onto this one.
#[test]
fn a_board_never_leaves_the_felt() {
    for n in [2_u8, 4, 5, 8] {
        let base = ring(n, 1.9);
        let (lo, hi) = base.extent().expect("seats");
        for shift in [
            Vec2::new(9.0, 9.0),
            Vec2::new(-9.0, 0.0),
            Vec2::new(0.0, -9.0),
            Vec2::new(3.0, -4.0),
        ] {
            let mut boards = [None; MAX_SEATS];
            boards[usize::from(n) - 1] = Some(Placed::new(shift, 0.3, 2.0, 1));
            let laid = lay(&base, &boards);
            let middle = laid.slots[usize::from(n) - 1].footprint_center();
            assert!(
                middle.cmpge(lo - 1e-4).all() && middle.cmple(hi + 1e-4).all(),
                "{n} seats, {shift}: {middle} outside {lo}..{hi}"
            );
        }
    }
}

/// A board is sized between half and twice the ring's, whatever is asked
/// or written.
#[test]
fn the_scale_is_held_between_its_limits() {
    assert_eq!(Placed::new(Vec2::ZERO, 0.0, 0.01, 0).scale(), MIN_SCALE);
    assert_eq!(Placed::new(Vec2::ZERO, 0.0, 40.0, 0).scale(), MAX_SCALE);
    assert_eq!(Placed::new(Vec2::ZERO, 0.0, f32::NAN, 0).scale(), MIN_SCALE);
    let written = Placed {
        scale: 90_000,
        ..Placed::UNTOUCHED
    };
    assert_eq!(written.scale(), MAX_SCALE);
    let base = ring(3, 2.0);
    let mut boards = [None; MAX_SEATS];
    boards[1] = Some(written);
    let laid = lay(&base, &boards);
    assert!((laid.slots[1].scale - base.slots[1].scale * MAX_SCALE).abs() < 1e-5);
}

/// A turn reads back in `(-180°, 180°]` and keeps its direction.
#[test]
fn a_turn_comes_round() {
    for (degrees, back) in [
        (30.0_f32, 30.0_f32),
        (190.0, -170.0),
        (-200.0, 160.0),
        (540.0, 180.0),
    ] {
        let p = Placed::new(Vec2::ZERO, degrees.to_radians(), 1.0, 0);
        assert!(
            (p.turn().to_degrees() - back).abs() < 0.02,
            "{degrees} → {}",
            p.turn().to_degrees()
        );
    }
}

/// The pointer's three grips: the body follows the pointer's travel, a
/// corner sizes by distance from the middle, the knob turns by bearing,
/// and with the modifier the board's own facing lands on a 15° step.
#[test]
fn the_pointer_moves_turns_and_sizes_a_board() {
    let base = ring(4, 2.0);
    let felt = base.extent().expect("seats");
    let slot = base.slots[1];
    let pivot = slot.footprint_center();
    let hold = |grip, at| Hold {
        board: 1,
        grip,
        from: Placed::UNTOUCHED,
        at,
        pivot,
    };
    let lay_one = |p: Placed| {
        let mut boards = [None; MAX_SEATS];
        boards[1] = Some(p);
        lay(&base, &boards).slots[1]
    };

    // The body: taken anywhere, the board's middle travels with the pointer.
    let at = pivot + Vec2::new(1.5, -0.7);
    let moved = lay_one(hold(Grip::Move, at).to(&slot, felt, at + Vec2::new(-3.0, 2.0), false));
    assert!(near(moved.footprint_center(), pivot + Vec2::new(-3.0, 2.0)));
    assert!((moved.facing - slot.facing).abs() < 1e-6 && (moved.scale - slot.scale).abs() < 1e-6);

    // A corner: taken at a distance, let go at one and a half times it.
    let at = pivot + Vec2::new(4.0, 3.0);
    let sized = lay_one(hold(Grip::Scale, at).to(&slot, felt, pivot + Vec2::new(6.0, 4.5), false));
    assert!((sized.scale / slot.scale - 1.5).abs() < 2e-3);
    assert!(
        near(sized.footprint_center(), pivot),
        "it grows about its middle"
    );

    // The knob: a quarter turn counter-clockwise round the middle.
    let at = pivot + Vec2::new(0.0, 5.0);
    let turned = hold(Grip::Turn, at).to(&slot, felt, pivot + Vec2::new(-5.0, 0.0), false);
    assert!((turned.turn() - core::f32::consts::FRAC_PI_2).abs() < 1e-3);
    let turned = lay_one(turned);
    let forward = turned.forward();
    let want = Vec2::from_angle(core::f32::consts::FRAC_PI_2).rotate(slot.forward());
    assert!(near(forward, want), "its forward turned with the pointer");
    assert!(
        near(turned.footprint_center(), pivot),
        "it turns about its middle"
    );

    // Snapped: a few degrees off a step lands on it, in the table's frame.
    let off = pivot + Vec2::from_angle(0.4).rotate(Vec2::new(5.0, 0.0));
    let snapped = lay_one(hold(Grip::Turn, pivot + Vec2::new(5.0, 0.0)).to(&slot, felt, off, true));
    let steps = snapped.facing / SNAP;
    assert!(
        (steps - steps.round()).abs() < 1e-3,
        "facing {}°",
        snapped.facing.to_degrees()
    );
}

/// Picking reads the board as drawn: a point is on a turned, sized board
/// exactly where its own frame says, and nowhere the ring's board was.
#[test]
fn a_turned_and_sized_board_holds_what_lies_on_it() {
    let base = ring(4, 2.0);
    let mut boards = [None; MAX_SEATS];
    boards[2] = Some(Placed::new(Vec2::new(0.05, -0.1), 0.7, 1.6, 1));
    let laid = lay(&base, &boards);
    let slot = laid.slots[2];
    let half = slot.footprint();
    let side = Vec2::new(slot.facing.cos(), -slot.facing.sin());
    let at = |a: f32, b: f32| slot.footprint_center() + side * a + slot.forward() * b;
    assert!(holds(&slot, at(0.0, 0.0)));
    assert!(holds(&slot, at(half.x * 0.98, half.y * 0.98)));
    assert!(holds(&slot, at(-half.x * 0.98, -half.y * 0.5)));
    assert!(!holds(&slot, at(half.x * 1.02, 0.0)));
    assert!(!holds(&slot, at(0.0, -half.y * 1.02)));
    // Its lanes lie on it, its piles beside its ground and still on it.
    for lane in LaneKind::ALL {
        assert!(holds(&slot, slot.lane_center(lane)));
    }
    for pile in PileKind::ALL {
        assert!(holds(&slot, slot.pile_center(pile)), "{pile:?}");
    }
}

/// Boards kept apart lie on the felt; where two meet, the one taken last
/// lies a rung over the other, and over a third it meets a rung more.
#[test]
fn boards_kept_apart_lie_on_the_felt_and_overlapping_ones_stack() {
    let base = ring(4, 2.0);
    let mut boards = [None; MAX_SEATS];
    // Board 2 (across) pulled down onto mine, then board 1 onto both.
    let mine = base.slots[0].footprint_center();
    let (lo, hi) = base.extent().expect("seats");
    let size = hi - lo;
    let onto = |i: usize, to: Vec2| (to - base.slots[i].footprint_center()) / size;
    boards[2] = Some(Placed::new(
        onto(2, mine + Vec2::new(2.0, 1.0)),
        0.0,
        1.0,
        0,
    ));
    to_top(&mut boards, 2);
    let laid = lay(&base, &boards);
    let r = raises(&laid, &boards);
    assert_eq!((r[0], r[2]), (0.0, RAISE), "the last taken lies on top");
    assert_eq!((r[1], r[3]), (0.0, 0.0), "the others overlap nothing");

    boards[1] = Some(Placed::new(
        onto(1, mine + Vec2::new(-1.0, 1.5)),
        0.4,
        1.0,
        0,
    ));
    to_top(&mut boards, 1);
    let laid = lay(&base, &boards);
    assert!(overlap(&laid.slots[1], &laid.slots[2]) && overlap(&laid.slots[1], &laid.slots[0]));
    let r = raises(&laid, &boards);
    assert_eq!((r[0], r[2], r[1]), (0.0, RAISE, 2.0 * RAISE));

    // Taking mine lifts it over both.
    to_top(&mut boards, 0);
    let r = raises(&lay(&base, &boards), &boards);
    assert!(r[0] > r[1] && r[1] > r[2], "{r:?}");
}

/// Taking a board puts it on top and closes the others' ranks up.
#[test]
fn taking_a_board_puts_it_on_top() {
    let mut boards = [None; MAX_SEATS];
    to_top(&mut boards, 3);
    to_top(&mut boards, 1);
    to_top(&mut boards, 3);
    let rank = |boards: &Boards, i: usize| boards[i].map_or(0, |p| p.rank);
    assert_eq!((rank(&boards, 1), rank(&boards, 3)), (1, 2));
    to_top(&mut boards, 5);
    assert_eq!(
        (rank(&boards, 1), rank(&boards, 3), rank(&boards, 5)),
        (1, 2, 3)
    );
    to_top(&mut boards, 1);
    assert_eq!(
        (rank(&boards, 3), rank(&boards, 5), rank(&boards, 1)),
        (1, 2, 3)
    );
}

/// The placements read back as written; a count, a seat or an entry this
/// build cannot use is dropped and never the rest.
#[test]
fn free_boards_read_back_and_drop_what_they_cannot_use() {
    let mut free = FreeBoards::default();
    let mut four = [None; MAX_SEATS];
    four[1] = Some(Placed::new(Vec2::new(-0.12, 0.03), 0.785, 1.25, 1));
    four[3] = Some(Placed::new(Vec2::ZERO, 0.0, 0.5, 2));
    free.set(4, &four);
    let mut two = [None; MAX_SEATS];
    two[0] = Some(Placed::new(Vec2::new(0.0, -0.05), 0.0, 1.0, 1));
    free.set(2, &two);
    let json = serde_json::to_string(&free).expect("writes");
    let back: FreeBoards = serde_json::from_str(&json).expect("reads");
    assert_eq!(back, free);
    assert_eq!(back.at(4), four);
    assert_eq!(back.at(2), two);
    assert_eq!(back.at(5), [None; MAX_SEATS]);

    let read: FreeBoards = serde_json::from_str(
        r#"{
            "4": {"1": {"x": -1200, "y": 300, "turn": 4500, "scale": 1250, "rank": 1},
                  "7": {"x": 5},
                  "two": {"x": 5},
                  "2": "a board"},
            "1": {"0": {"x": 5}},
            "12": {"0": {"x": 5}},
            "3": [1, 2],
            "5": {"0": {"x": 300, "colour": "red"}}
        }"#,
    )
    .expect("never refuses");
    let four = read.at(4);
    assert_eq!(
        four[1],
        Some(Placed {
            x: -1200,
            y: 300,
            turn: 4500,
            scale: 1250,
            rank: 1
        })
    );
    assert_eq!(four[7], None, "a seat past the count");
    assert_eq!(four[2], None, "not a placement");
    assert_eq!(read.at(3), [None; MAX_SEATS]);
    assert_eq!(
        read.at(5)[0],
        Some(Placed {
            x: 300,
            ..Placed::UNTOUCHED
        }),
        "an unknown field is passed over, a missing one untouched"
    );
    for garbage in ["[]", "7", "\"free\"", "null"] {
        let read: FreeBoards = serde_json::from_str(garbage).expect("never refuses");
        assert_eq!(read, FreeBoards::default());
    }
}
