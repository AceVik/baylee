//! Behavioral tests for Talara's Battalion.

#[allow(clippy::wildcard_imports)]
use super::*;

fn talara_s_battalion() -> CardIndex {
    card_index("08c7a6f5-7e25-4f8d-9e4a-aec7248e45fa")
}

#[test]
fn talara_s_battalion_requires_prior_green_spell_this_turn() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[talara_s_battalion(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fsts = all_on_battlefield(&engine, p0, forest());
    for &land in &fsts[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    let battalion = in_hand(&engine, p0, talara_s_battalion()).expect("battalion in hand");
    assert!(
        !priority_offer(&engine).castable.contains(&battalion),
        "blocked before casting another green spell"
    );

    // Spend 1 green to cast Llanowar Elves; remaining floating + 3rd Forest casts Battalion.
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: fsts[2] })
        .unwrap();
    assert!(priority_offer(&engine).castable.contains(&battalion));
    cast_with_floating(&mut engine, p0, talara_s_battalion());
    pass_until(&mut engine, stack_is_empty);

    let out = on_battlefield(&engine, p0, talara_s_battalion()).expect("battalion resolved");
    assert_eq!(pt(&engine, out), (4, 3));
    assert!(keywords(&engine, out).contains(KeywordSet::TRAMPLE));
}
