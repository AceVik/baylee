//! Mirror of the Forebears behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mirror_of_the_forebears() -> CardIndex {
    card_index("9eaeb54b-73a8-43cc-b4d8-ed8b5eb19646")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn mirror_of_the_forebears_becomes_artifact_copy_of_chosen_type_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[serra_angel(), benalish_hero(), plains(), plains(), plains()],
        )
        .hand(0, &[mirror_of_the_forebears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let two_plains: Vec<ObjectId> = all_on_battlefield(&engine, p0, plains())
        .into_iter()
        .take(2)
        .collect();
    tap_mana_where(&mut engine, p0, |id| two_plains.contains(&id));
    cast_with_floating(&mut engine, p0, mirror_of_the_forebears());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::ANGEL),
        )
        .expect("choose Angel");
    pass_until(&mut engine, stack_is_empty);

    let mirror = on_battlefield(&engine, p0, mirror_of_the_forebears()).expect("Mirror on board");
    let angel = on_battlefield(&engine, p0, serra_angel()).expect("Angel on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");

    let last_plains: Vec<ObjectId> = all_on_battlefield(&engine, p0, plains())
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .collect();
    tap_mana_where(&mut engine, p0, |id| last_plains.contains(&id));
    activate(&mut engine, p0, mirror_of_the_forebears(), 0);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&angel));
    assert!(!options.contains(&hero), "non-Angel excluded");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: Vec::new(),
            },
        )
        .expect("target Angel");
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, mirror).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, mirror).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, mirror), (4, 4));
    assert!(keywords(&engine, mirror).contains(KeywordSet::FLYING.union(KeywordSet::VIGILANCE)));

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, mirror).contains(TypeSet::CREATURE));
    assert!(types(&engine, mirror).contains(TypeSet::ARTIFACT));
}
