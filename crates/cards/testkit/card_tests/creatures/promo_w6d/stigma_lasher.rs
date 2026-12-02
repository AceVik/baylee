//! Behavioral tests for Stigma Lasher.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stigma_lasher() -> CardIndex {
    card_index("7e4a1286-cac6-491f-a32d-64fb98d35de2")
}

#[test]
fn stigma_lasher_stops_damaged_player_from_gaining_life_even_after_leaving() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[stigma_lasher(), gray_ogre(), plains()])
        .battlefield(1, &[gray_ogre(), plains()])
        .hand(0, &[swords_to_plowshares()])
        .hand(1, &[swords_to_plowshares()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lasher = on_battlefield(&engine, p0, stigma_lasher()).expect("lasher on board");
    assert!(keywords(&engine, lasher).contains(KeywordSet::WITHER));

    let _ = attack_and_collect_blocks(&mut engine, lasher, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 18);

    // Effect lasts for the rest of the game even after Stigma Lasher dies.
    kill(&mut engine, lasher);

    let own_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("p0 ogre on board");
    cast_from_hand(&mut engine, p0, swords_to_plowshares());
    aim_at(&mut engine, p0, own_ogre);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22, "p0 still gains life");

    reach_their_main_phase(&mut engine, p1);
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("p1 ogre on board");
    cast_from_hand(&mut engine, p1, swords_to_plowshares());
    aim_at(&mut engine, p1, opp_ogre);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().players[1].life,
        18,
        "p1 still cannot gain life"
    );
}
