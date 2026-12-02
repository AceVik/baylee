//! `crates/cards/sets/2008/src/mor/lightning_crafter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lightning_crafter() -> CardIndex {
    card_index("d0f81e9c-b890-4fa1-9f7e-868dff33b6a7")
}

#[test]
fn lightning_crafter_champions_goblin_and_bolts_any_target() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[festering_goblin()])
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[lightning_crafter(), hero_s_downfall()]),
    );
    let gob = on_battlefield(&e, p0, festering_goblin()).expect("Goblin");
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, lightning_crafter());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![gob]);
    pass_until(&mut e, stack_is_empty);

    let crafter = on_battlefield(&e, p0, lightning_crafter()).expect("Crafter");
    assert_eq!(e.state().object(gob).expect("championed").zone, Zone::Exile);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, lightning_crafter(), 1);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(ogre).expect("bolted Ogre").zone,
        Zone::Graveyard
    );

    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![crafter], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(gob).expect("returned Goblin").zone,
        Zone::Battlefield
    );
}
