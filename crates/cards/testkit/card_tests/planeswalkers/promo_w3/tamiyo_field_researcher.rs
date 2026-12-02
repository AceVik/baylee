//! `crates/cards/sets/2016/src/emn/tamiyo_field_researcher.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("9cf99129-f51a-4418-a8cc-8ca2992b17fa")
}

#[test]
fn tamiyo_field_researcher_combat_draw_and_freeze() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[serra_angel()])
        .battlefield(1, &[sol_ring(), gray_ogre()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 1);
    float_mana(&mut engine, p0, ManaColor::White, 1);
    float_mana(&mut engine, p0, ManaColor::Blue, 2);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    // +1 watches Serra Angel until your next turn; unblocked combat damage draws a card.
    let angel = on_battlefield(&engine, p0, serra_angel()).expect("my angel");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    attack_and_collect_blocks(&mut engine, angel, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 16);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    // -2 on next turn taps two opponent nonland permanents and prevents them untapping on next untap.
    cross_into_the_next_own_main(&mut engine, p0);
    let ring = on_battlefield(&engine, p1, sol_ring()).expect("opp ring");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opp ogre");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ring, ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, ring));
    assert!(is_tapped(&engine, ogre));

    reach_their_main_phase(&mut engine, p1);
    assert!(is_tapped(&engine, ring));
    assert!(is_tapped(&engine, ogre));
}

#[test]
fn tamiyo_field_researcher_ultimate_draws_three_and_casts_hand_free() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .hand(0, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tamiyo = on_battlefield(&engine, p0, card()).expect("Tamiyo");
    add_loyalty(&mut engine, p0, tamiyo, 3);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 3
    );

    let angel = in_hand(&engine, p0, serra_angel()).expect("angel in hand");
    engine
        .apply(p0, PlayerAction::CastSpell { card: angel })
        .unwrap();
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let mode = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Alternative(_)))
            .expect("free alternative cast mode offered");
        engine.apply(p0, PlayerAction::ChooseMode(mode)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, serra_angel()).is_some());
}
