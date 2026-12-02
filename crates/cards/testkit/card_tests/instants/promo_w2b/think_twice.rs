//! `cards/instants/promo_w2b/think_twice.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn think_twice() -> CardIndex {
    card_index("fa85c5a2-8e83-4624-a35a-a0bbf17ecbb4")
}

#[test]
fn think_twice_draws_a_card_and_flashback_draws_again_then_exiles() {
    let mut engine = lk::game(SEED, &[], &[], &[think_twice()], &[]);
    let tt_id = in_hand(&engine, lk::P0, think_twice()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, think_twice());
    lk::settle(&mut engine);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before
    );
    assert_eq!(kit::zone_of(&engine, tt_id), Zone::Graveyard);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: tt_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::settle(&mut engine);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before + 1
    );
    assert_eq!(kit::zone_of(&engine, tt_id), Zone::Exile);
}
