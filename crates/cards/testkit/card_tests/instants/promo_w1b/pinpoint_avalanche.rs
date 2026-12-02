//! `cards/instants/promo_w1b/pinpoint_avalanche.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn pinpoint_avalanche() -> CardIndex {
    card_index("d619cce4-036a-4da2-ae64-f43fc095ebe9")
}

#[test]
fn pinpoint_avalanche_deals_four_unpreventable_damage_to_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HORNED_TURTLE, sol_ring()],
        &[pinpoint_avalanche()],
        &[index::HEALING_SALVE],
    );
    let turtle = lk::obj(&engine, lk::P1, index::HORNED_TURTLE);
    let ring = lk::obj(&engine, lk::P1, sol_ring());

    // P1 casts Healing Salve mode 1 to shield Horned Turtle (1/4) from the next 3 damage.
    reach_their_main_phase(&mut engine, lk::P1);
    lk::float(&mut engine, lk::P1, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, lk::P1, index::HEALING_SALVE);
    let slot = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine
        .apply(lk::P1, PlayerAction::ChooseMode(slot))
        .unwrap();
    lk::aim(&mut engine, &[turtle], &[]);
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    // P1 passes priority to P0, who casts Pinpoint Avalanche on Horned Turtle.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut engine, lk::P0, pinpoint_avalanche());
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected creature target choice");
    };
    assert!(options.contains(&turtle));
    assert!(!options.contains(&ring), "noncreature excluded");
    assert!(player_options.is_empty(), "cannot target players");
    lk::aim(&mut engine, &[turtle], &[]);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, lk::P1, index::HORNED_TURTLE).is_some(),
        "4 unpreventable damage bypasses Healing Salve shield and kills 1/4"
    );
}
