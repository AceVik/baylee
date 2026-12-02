//! Behavioral test for `cards/enchantments/kindred/auras/mv_2/lignify.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lignify() -> CardIndex {
    card_index("63625b26-3a19-4c3c-b18a-91247bb2a40c")
}

#[test]
fn lignify_makes_enchanted_creature_zero_four_treefolk_with_no_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[lignify(), lignify()])
        .battlefield(1, &[serra_angel(), baleful_strix()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let strix = on_battlefield(&engine, p1, baleful_strix()).unwrap();

    // 1. 4/4 Angel (Flying, Vigilance) becomes 0/4 Treefolk with no Angel subtype or keywords.
    cast_aura_on(&mut engine, p0, lignify(), angel);
    assert_eq!(pt(&engine, angel), (0, 4));
    assert!(!keywords(&engine, angel).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, angel).contains(KeywordSet::VIGILANCE));
    let angel_chars = engine.state().object(angel).unwrap().characteristics();
    assert!(
        angel_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::TREEFOLK)
    );
    assert!(
        !angel_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ANGEL)
    );

    // 2. Artifact Creature loses Bird + Flying + Deathtouch, retains Artifact & Creature types.
    cast_aura_on(&mut engine, p0, lignify(), strix);
    assert_eq!(pt(&engine, strix), (0, 4));
    assert!(!keywords(&engine, strix).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, strix).contains(KeywordSet::DEATHTOUCH));
    let strix_chars = engine.state().object(strix).unwrap().characteristics();
    assert!(strix_chars.types.contains(TypeSet::ARTIFACT));
    assert!(strix_chars.types.contains(TypeSet::CREATURE));
    assert!(
        strix_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::TREEFOLK)
    );
    assert!(
        !strix_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::BIRD)
    );
}
