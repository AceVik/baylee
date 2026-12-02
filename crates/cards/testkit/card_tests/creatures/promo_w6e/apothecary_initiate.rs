//! `crates/cards/sets/2008/src/shm/apothecary_initiate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn apothecary_initiate() -> CardIndex {
    card_index("a74d80ec-9f42-418d-ab98-897acc23c319")
}

#[test]
fn apothecary_initiate_gains_life_when_paying_on_white_spell() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[apothecary_initiate()])
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[swords_to_plowshares()]),
    );
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, swords_to_plowshares());
    choose_targets(&mut e, p0, vec![ogre], vec![]);

    pass_until(&mut e, |eng| matches!(eng.pending(), Pending::YesNo { .. }));
    e.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);

    assert_eq!(e.state().players[0].life, 21);
    assert_eq!(e.state().object(ogre).expect("exiled").zone, Zone::Exile);
}
