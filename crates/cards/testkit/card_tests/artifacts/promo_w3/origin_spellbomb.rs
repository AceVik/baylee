#[allow(clippy::wildcard_imports)]
use super::*;

fn origin_spellbomb() -> CardIndex {
    card_index("3de0e14f-c917-4c00-8341-1170ac9b3cbc")
}

#[test]
fn origin_spellbomb_creates_myr_token_and_optionally_draws_for_w() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[origin_spellbomb(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, origin_spellbomb(), 0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, origin_spellbomb()).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (1, 1));
    assert!(types(&engine, tokens[0]).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, tokens[0]).contains(TypeSet::CREATURE));
}
