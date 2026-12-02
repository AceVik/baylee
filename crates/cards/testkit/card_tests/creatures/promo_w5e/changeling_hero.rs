//! `crates/cards/sets/2007/src/lrw/changeling_hero.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn changeling_hero() -> CardIndex {
    card_index("fc893d4a-debd-4df0-ae83-d3ebd2f0fefe")
}

#[test]
fn changeling_hero_champions_and_deals_lifelink_combat_damage() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[gray_ogre()])
            .hand(0, &[changeling_hero()]),
    );
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, changeling_hero());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![ogre]);
    pass_until(&mut e, stack_is_empty);

    let hero = on_battlefield(&e, p0, changeling_hero()).expect("Hero");
    assert_eq!(
        e.state().object(ogre).expect("championed").zone,
        Zone::Exile
    );
    assert!(
        e.state()
            .object(hero)
            .expect("Hero")
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ANGEL)
    );
    assert!(keywords(&e, hero).contains(KeywordSet::LIFELINK));

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(hero, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(
        (e.state().players[0].life, e.state().players[1].life),
        (24, 16)
    );
}
