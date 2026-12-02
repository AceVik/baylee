//! Forebear's Blade behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn forebear_s_blade() -> CardIndex {
    card_index("f9af02f3-6ab1-469c-9d37-e8f6fa9608c4")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn forebears_blade_grants_stats_keywords_and_reattaches_when_equipped_dies() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                forebear_s_blade(),
                benalish_hero(),
                ornithopter(),
                plains(),
                plains(),
                plains(),
                mountain(),
            ],
        )
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let blade = on_battlefield(&engine, p0, forebear_s_blade()).expect("Blade on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let thopter = on_battlefield(&engine, p0, ornithopter()).expect("Ornithopter on board");

    let plains_list = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| plains_list.contains(&id));
    activate(&mut engine, p0, forebear_s_blade(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(blade).unwrap().attached_to,
        Some(hero)
    );
    assert_eq!(pt(&engine, hero), (4, 1));
    assert!(keywords(&engine, hero).contains(KeywordSet::VIGILANCE.union(KeywordSet::TRAMPLE)));

    // Kill the 4/1 equipped Hero; Blade triggers and attaches to Ornithopter.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("bolt Hero");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![thopter],
                players: Vec::new(),
            },
        )
        .expect("reattach Blade to Ornithopter");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, benalish_hero()).is_none());
    assert_eq!(
        engine.state().object(blade).unwrap().attached_to,
        Some(thopter)
    );
    assert_eq!(pt(&engine, thopter), (3, 2));
    assert!(keywords(&engine, thopter).contains(KeywordSet::VIGILANCE.union(KeywordSet::TRAMPLE)));
}
