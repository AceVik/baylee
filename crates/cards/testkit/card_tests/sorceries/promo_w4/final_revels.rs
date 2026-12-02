//! `cards/sorceries/promo_w4/final_revels.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "978aef8e-6af8-4838-97ce-afb84baa9edc"
fn final_revels() -> CardIndex {
    card_index("978aef8e-6af8-4838-97ce-afb84baa9edc")
}

/// `Final Revels` (`{4}{B}`): Mode 0 gives all creatures `+2/+0` until end of
/// turn, and Mode 1 gives all creatures `-0/-2` until end of turn.
#[test]
fn final_revels_pumps_all_power_or_shrinks_all_toughness_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Mode 0: all creatures (both players) get +2/+0 until end of turn.
    let mut pump = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[final_revels()])
        .start();
    keep_mulligans(&mut pump);
    reach_main_phase(&mut pump, p0);

    let p0_bears = on_battlefield(&pump, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_bears = on_battlefield(&pump, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut pump, p0, final_revels());
    let m0 = choose_cast_kind(&pump, CastModeKind::Mode(0));
    pump.apply(p0, PlayerAction::ChooseMode(m0)).unwrap();
    pass_until(&mut pump, stack_is_empty);

    assert_eq!(pt(&pump, p0_bears), (4, 2));
    assert_eq!(pt(&pump, p1_bears), (4, 2));

    reach_their_main_phase(&mut pump, p1);
    assert_eq!(pt(&pump, p0_bears), (2, 2));
    assert_eq!(pt(&pump, p1_bears), (2, 2));

    // Mode 1: all creatures get -0/-2 until end of turn (killing 2/2s and shrinking 4/4).
    let mut shrink = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                fangren_hunter(),
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[final_revels()])
        .start();
    keep_mulligans(&mut shrink);
    reach_main_phase(&mut shrink, p0);

    let hunter = on_battlefield(&shrink, p0, fangren_hunter()).unwrap();

    cast_from_hand(&mut shrink, p0, final_revels());
    let m1 = choose_cast_kind(&shrink, CastModeKind::Mode(1));
    shrink.apply(p0, PlayerAction::ChooseMode(m1)).unwrap();
    pass_until(&mut shrink, stack_is_empty);

    assert!(in_graveyard(&shrink, p0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&shrink, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(pt(&shrink, hunter), (4, 2));

    reach_their_main_phase(&mut shrink, p1);
    assert_eq!(pt(&shrink, hunter), (4, 4), "-0/-2 wore off at end of turn");
}
