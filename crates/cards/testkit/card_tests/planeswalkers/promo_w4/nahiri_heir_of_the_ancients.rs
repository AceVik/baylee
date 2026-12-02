//! `crates/cards/sets/2020/src/pznr/nahiri_heir_of_the_ancients.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nahiri_heir_of_the_ancients() -> CardIndex {
    card_index("39bbc4cf-53fe-47dd-8ba3-1a59b1fa7dd1")
}

#[test]
fn nahiri_heir_of_the_ancients_equips_warrior_digs_and_deals_damage() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[nahiri_heir_of_the_ancients(), lightning_greaves()])
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[lightning_greaves()]),
    );
    let greaves = on_battlefield(&e, p0, lightning_greaves()).expect("Greaves");
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");

    activate(&mut e, p0, nahiri_heir_of_the_ancients(), 0);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![greaves]);
    pass_until(&mut e, stack_is_empty);
    let warrior = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, warrior), (1, 1));
    assert!(keywords(&e, warrior).contains(KeywordSet::HASTE));
    assert!(keywords(&e, warrior).contains(KeywordSet::SHROUD));

    cross_turn(&mut e, p0, p1);
    let top_greaves = hand_to_library_top(&mut e, p0, lightning_greaves());
    activate(&mut e, p0, nahiri_heir_of_the_ancients(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![top_greaves]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(top_greaves).expect("found Greaves").zone,
        Zone::Hand
    );

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, nahiri_heir_of_the_ancients(), 2);
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(foe_ogre).expect("dead Ogre").zone,
        Zone::Graveyard
    );
}
