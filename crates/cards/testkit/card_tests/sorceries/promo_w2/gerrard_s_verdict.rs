//! `Gerrard's Verdict` (`APC`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn gerrard_s_verdict() -> CardIndex {
    card_index("670b5dfb-ffdf-43ed-acc3-855006e352fc")
}

/// `Gerrard's Verdict` forces target player to discard two cards and gains the
/// caster 3 life for each land card discarded this way (0, 3, or 6 life).
#[test]
fn gerrards_verdict_gains_three_life_per_discarded_land() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Case 1: opponent discards 2 lands -> caster gains 6 life.
    let mut two_lands = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), swamp()])
        .hand(0, &[gerrard_s_verdict()])
        .hand(1, &[plains(), swamp(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut two_lands);
    reach_main_phase(&mut two_lands, p0);

    let l1 = in_hand(&two_lands, p1, plains()).unwrap();
    let l2 = in_hand(&two_lands, p1, swamp()).unwrap();
    cast_from_hand(&mut two_lands, p0, gerrard_s_verdict());
    two_lands.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut two_lands, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = two_lands.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (p1, 2, 2));
    two_lands
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![l1, l2],
            },
        )
        .unwrap();
    pass_until(&mut two_lands, |e| at_rest(e, p0));

    assert_eq!(life_of(&two_lands, p0), 26);
    assert_eq!(
        two_lands.state().zones.list(ZoneLocation::Hand(p1)).len(),
        1
    );

    // Case 2: opponent discards 1 land + 1 nonland -> caster gains 3 life.
    let mut one_land = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), swamp()])
        .hand(0, &[gerrard_s_verdict()])
        .hand(1, &[plains(), index::GRIZZLY_BEARS, sol_ring()])
        .start();
    keep_mulligans(&mut one_land);
    reach_main_phase(&mut one_land, p0);

    let l1 = in_hand(&one_land, p1, plains()).unwrap();
    let bear = in_hand(&one_land, p1, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut one_land, p0, gerrard_s_verdict());
    one_land.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut one_land, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    one_land
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![l1, bear],
            },
        )
        .unwrap();
    pass_until(&mut one_land, |e| at_rest(e, p0));

    assert_eq!(life_of(&one_land, p0), 23);

    // Case 3: opponent discards 2 nonlands -> caster gains 0 life.
    let mut zero_lands = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), swamp()])
        .hand(0, &[gerrard_s_verdict()])
        .hand(1, &[index::GRIZZLY_BEARS, sol_ring()])
        .start();
    keep_mulligans(&mut zero_lands);
    reach_main_phase(&mut zero_lands, p0);

    let n1 = in_hand(&zero_lands, p1, index::GRIZZLY_BEARS).unwrap();
    let n2 = in_hand(&zero_lands, p1, sol_ring()).unwrap();
    cast_from_hand(&mut zero_lands, p0, gerrard_s_verdict());
    zero_lands
        .apply(p0, PlayerAction::ChoosePlayer(p1))
        .unwrap();
    pass_until(&mut zero_lands, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    zero_lands
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![n1, n2],
            },
        )
        .unwrap();
    pass_until(&mut zero_lands, |e| at_rest(e, p0));

    assert_eq!(life_of(&zero_lands, p0), 20);
    assert!(
        zero_lands
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .is_empty()
    );
}
