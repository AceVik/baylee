#[allow(clippy::wildcard_imports)]
use super::*;

fn junktroller() -> CardIndex {
    card_index("6ef46fd7-82db-45d3-b02e-7312384577f3")
}

#[test]
fn junktroller_defends_and_tucks_graveyard_cards_to_owners_library_bottom() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[junktroller()])
        .hand(0, &[lightning_bolt()])
        .hand(1, &[disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let roller = on_battlefield(&engine, p0, junktroller()).unwrap();
    assert!(keywords(&engine, roller).contains(KeywordSet::DEFENDER));

    let own_bolt = hand_to_graveyard(&mut engine, p0, lightning_bolt());
    let opp_dis = hand_to_graveyard(&mut engine, p1, disenchant());

    // Defender cannot attack.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(!attackers.contains(&roller));
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    // Put opponent's graveyard card on the bottom of opponent's library.
    activate(&mut engine, p0, junktroller(), 0);
    let opts = aim_at(&mut engine, p0, opp_dis);
    assert!(opts.contains(&own_bolt));
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, disenchant()).is_none());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p1)).first(),
        Some(&opp_dis),
        "tucked card sits on bottom of its owner's library"
    );

    // Next own turn: put own graveyard card on bottom of own library.
    advance_to_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, junktroller(), 0);
    let _ = aim_at(&mut engine, p0, own_bolt);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, lightning_bolt()).is_none());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).first(),
        Some(&own_bolt)
    );
}
