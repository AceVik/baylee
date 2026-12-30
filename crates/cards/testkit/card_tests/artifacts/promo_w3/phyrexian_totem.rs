#[allow(clippy::wildcard_imports)]
use super::*;

fn phyrexian_totem() -> CardIndex {
    card_index("65afedc9-9446-4417-8576-807279061342")
}

#[test]
fn phyrexian_totem_adds_black_animates_with_trample_and_sacrifices_on_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[phyrexian_totem(), swamp(), swamp(), swamp()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let totem = on_battlefield(&engine, p0, phyrexian_totem()).unwrap();
    let swamps = all_on_battlefield(&engine, p0, swamp());
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    // Tap all 3 Swamps to animate ({2}{B}) -> 5/5 black Phyrexian Horror artifact creature with trample.
    for s in &swamps {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *s })
            .unwrap();
    }
    activate(&mut engine, p0, phyrexian_totem(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, totem), (5, 5));
    assert!(keywords(&engine, totem).contains(KeywordSet::TRAMPLE));
    let ty = types(&engine, totem);
    assert!(ty.contains(TypeSet::ARTIFACT) && ty.contains(TypeSet::CREATURE));
    let chars = engine.state().object(totem).unwrap().characteristics();
    assert!(chars.colors.contains(baylee_core::color::Color::Black));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::PHYREXIAN)
    );
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::HORROR)
    );

    // Blocked by 2/2 Gray Ogre -> deals 3 trample damage and takes 2 damage -> must sacrifice 2 permanents.
    let _ = attack_and_collect_blocks(&mut engine, totem, p1);
    legends_kit::block(&mut engine, &[(ogre, totem)]);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    let Pending::ChooseCards { min, max, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert_eq!((min, max), (2, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![totem, swamps[2]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p1), 17);
    assert_eq!(all_on_battlefield(&engine, p0, swamp()).len(), 1);

    // Next turn Totem reverts to noncreature artifact and taps for {B}.
    next_own_main(&mut engine, p0);
    assert!(!types(&engine, totem).contains(TypeSet::CREATURE));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: totem,
                ability_index: 0,
            },
        )
        .unwrap();
    assert_eq!(legends_kit::pool_of(&engine, p0, ManaColor::Black), 1);
}

#[test]
fn phyrexian_totem_changed_condition() {
    baylee_card_testkit::card_tests::departure::animation(card_index(
        "65afedc9-9446-4417-8576-807279061342",
    ));
}
