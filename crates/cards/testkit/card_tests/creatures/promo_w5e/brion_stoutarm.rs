//! `crates/cards/sets/2007/src/lrw/brion_stoutarm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn brion_stoutarm() -> CardIndex {
    card_index("b816b3cc-ae4b-4fb7-8b1a-e01ab83459a3")
}

#[test]
fn brion_stoutarm_flings_creature_with_lifelink() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain()).battlefield(0, &[brion_stoutarm(), earth_elemental()]),
    );
    let elem = on_battlefield(&e, p0, earth_elemental()).expect("Elemental");
    float_all_mana(&mut e, p0, 1);
    activate(&mut e, p0, brion_stoutarm(), 0);
    choose_targets(&mut e, p0, vec![], vec![p1]);
    choose_objects(&mut e, p0, vec![elem]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(elem).expect("sacrificed").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().players[0].life, 24);
    assert_eq!(e.state().players[1].life, 16);
}
