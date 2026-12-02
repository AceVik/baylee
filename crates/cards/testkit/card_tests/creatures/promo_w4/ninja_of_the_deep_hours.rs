//! `cards/creatures/promo_w4/ninja_of_the_deep_hours.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ninja_of_the_deep_hours() -> CardIndex {
    card_index("1f3c2b00-0000-4ae1-9650-9553accac52e")
}

/// Ninja of the Deep Hours ({3}{U} 2/2 Human Ninja):
/// "Ninjutsu {1}{U}"
/// "Whenever this creature deals combat damage to a player, you may draw a
/// card."
#[test]
fn ninja_of_the_deep_hours_ninjutsus_in_and_draws_a_card_on_combat_damage() {
    let mut e = lk::game(
        SEED,
        &[ornithopter()],
        &[],
        &[ninja_of_the_deep_hours()],
        &[],
    );
    let thopter = lk::obj(&e, lk::P0, ornithopter());

    let _offer = lk::attack(&mut e, &[thopter]);
    lk::block(&mut e, &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    activate(&mut e, lk::P0, ninja_of_the_deep_hours(), 0);
    let Pending::ChooseCards {
        player,
        prompt: ChoicePrompt::CostReturn,
        ..
    } = e.pending().clone()
    else {
        panic!("expected CostReturn prompt, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Hand);
    let ninja = lk::obj(&e, lk::P0, ninja_of_the_deep_hours());
    assert_eq!(pt(&e, ninja), (2, 2));
    let hand_before_damage = hand_size(&e, lk::P0);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(hand_size(&e, lk::P0), hand_before_damage + 1);
}
