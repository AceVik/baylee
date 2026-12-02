//! `crates/cards/sets/2019/src/pwar/davriel_rogue_shadowmage.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("1bd5e51f-f9a5-4eb7-bda2-957310602c20")
}

#[test]
fn davriel_rogue_shadowmage_upkeep_trigger_and_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[card()])
        .hand(1, &[forest(), plains(), swamp(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Black, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    // Opponent has >1 cards in hand; -1 makes them discard one, upkeep does not burn at 6 cards.
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p1)).len();
    activate(&mut engine, p0, card(), 1);
    target_player(&mut engine, p0, p1);
    settle_with_answers(&mut engine);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        hand_before - 1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.state().players[1].life, 20);

    // Trim opponent's hand to 1 card so Davriel triggers at the beginning of opponent's upkeep.
    let opp_cards = engine.state().zones.list(ZoneLocation::Hand(p1)).clone();
    for id in opp_cards.into_iter().skip(1) {
        engine
            .dev_state_mut(p0)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Exile(p1),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.state().players[1].life, 18);
}
