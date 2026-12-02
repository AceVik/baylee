//! `crates/cards/sets/2019/src/pwar/jaya_venerated_firemage.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("10a87c58-2d8b-4658-b7d6-8dcbb44a2d2f")
}

#[test]
fn jaya_venerated_firemage_amplifies_other_red_sources_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[card(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Red, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    // Jaya's own -2 deals 2 damage (not amplified by "another red source").
    activate(&mut engine, p0, card(), 1);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 18);

    // Another red source you control (Lightning Bolt) deals 3 + 1 = 4 damage.
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 14);
}
