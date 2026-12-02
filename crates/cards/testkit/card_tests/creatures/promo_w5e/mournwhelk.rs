//! `crates/cards/sets/2007/src/lrw/mournwhelk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mournwhelk() -> CardIndex {
    card_index("10277cc5-f53b-4b33-bd68-edb0534a2040")
}

#[test]
fn mournwhelk_evoke_makes_target_player_discard_two_cards() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .hand(0, &[mournwhelk()])
            .hand(1, &[swamp(), swamp(), swamp()]),
    );
    let opp_hand = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, mournwhelk());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    choose_objects(&mut e, p1, options[..2].to_vec());
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, mournwhelk()).is_none());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand - 2
    );
}
