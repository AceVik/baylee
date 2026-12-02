//! `crates/cards/sets/2007/src/lrw/masked_admirers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn masked_admirers() -> CardIndex {
    card_index("ea97fc76-3a32-414c-aa12-87be1a0eb9f3")
}

#[test]
fn masked_admirers_draws_on_etb_and_recovers_from_graveyard() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .hand(0, &[masked_admirers(), hero_s_downfall(), llanowar_elves()]),
    );
    float_all_mana(&mut e, p0, 10);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    cast_with_floating(&mut e, p0, masked_admirers());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );

    let admirers = on_battlefield(&e, p0, masked_admirers()).expect("Masked Admirers");
    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![admirers], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(admirers).expect("in GY").zone,
        Zone::Graveyard
    );

    cast_with_floating(&mut e, p0, llanowar_elves());
    pass_until(&mut e, |eng| matches!(eng.pending(), Pending::YesNo { .. }));
    e.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(admirers).expect("returned").zone,
        Zone::Hand
    );
}
