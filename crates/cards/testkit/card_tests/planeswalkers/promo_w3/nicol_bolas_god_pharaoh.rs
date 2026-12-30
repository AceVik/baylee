//! `crates/cards/sets/2017/src/hou/nicol_bolas_god_pharaoh.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("cb33e07b-9599-4979-991f-df0c43ddac31")
}

#[test]
fn nicol_bolas_god_pharaoh_plus_two_and_plus_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[card()])
        .hand(1, &[lightning_bolt(), island(), plains(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Seed p1 library top: island on top, lightning_bolt beneath it.
    let opp_bolt = hand_to_library_top(&mut engine, p1, lightning_bolt());
    let opp_island = hand_to_library_top(&mut engine, p1, island());

    float_mana(&mut engine, p0, ManaColor::Blue, 4);
    float_mana(&mut engine, p0, ManaColor::Black, 2);
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    // +2 exiles Island then Lightning Bolt; we cast opponent's Lightning Bolt for free.
    activate(&mut engine, p0, card(), 0);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(opp_island).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(opp_bolt).unwrap().zone, Zone::Exile);

    engine
        .apply(p0, PlayerAction::CastSpell { card: opp_bolt })
        .unwrap();
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 17);

    // +1 forces each opponent to exile two cards from hand.
    cross_into_the_next_own_main(&mut engine, p0);
    let opp_hand = engine.state().zones.list(ZoneLocation::Hand(p1)).len();
    activate(&mut engine, p0, card(), 1);
    settle_with_answers(&mut engine);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand - 2
    );
}

#[test]
fn nicol_bolas_god_pharaoh_burn_and_ultimate() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .battlefield(1, &[serra_angel(), sol_ring(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bolas = on_battlefield(&engine, p0, card()).expect("Bolas");
    activate(&mut engine, p0, card(), 2);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 13);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, bolas, 9);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    let ring = on_battlefield(&engine, p1, sol_ring()).expect("opp ring");
    activate(&mut engine, p0, card(), 3);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(ring).unwrap().zone, Zone::Exile);
    assert!(on_battlefield(&engine, p1, forest()).is_some());
}

#[test]
fn nicol_bolas_god_pharaoh_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::hand(
        card_index("cb33e07b-9599-4979-991f-df0c43ddac31"),
        simultaneous::Hand::Bolas,
    );
}
