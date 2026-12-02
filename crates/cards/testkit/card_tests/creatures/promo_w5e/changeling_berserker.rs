//! `crates/cards/sets/2007/src/lrw/changeling_berserker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn changeling_berserker() -> CardIndex {
    card_index("6a3dee57-9912-4c51-872e-2ec47acdaf52")
}

#[test]
fn changeling_berserker_is_every_type_champions_and_attacks_with_haste() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[gray_ogre()])
            .hand(0, &[changeling_berserker(), hero_s_downfall()]),
    );
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    float_all_mana(&mut e, p0, 7);
    cast_with_floating(&mut e, p0, changeling_berserker());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![ogre]);
    pass_until(&mut e, stack_is_empty);

    let berserker = on_battlefield(&e, p0, changeling_berserker()).expect("Berserker");
    assert_eq!(
        e.state().object(ogre).expect("championed").zone,
        Zone::Exile
    );
    let chars = e
        .state()
        .object(berserker)
        .expect("Berserker")
        .characteristics();
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DRAGON)
    );
    assert!(keywords(&e, berserker).contains(KeywordSet::HASTE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(berserker, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 15);

    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![berserker], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(ogre).expect("returned Ogre").zone,
        Zone::Battlefield
    );
}
