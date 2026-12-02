//! `cards/instants/promo_w2b/fortify.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn fortify() -> CardIndex {
    card_index("52ea24d4-d33d-40fc-8ffc-09ae625b908f")
}

#[test]
fn fortify_mode_zero_pumps_power_only_for_your_creatures_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears(), llanowar_elves()],
        &[grizzly_bears()],
        &[fortify()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let my_elves = lk::obj(&engine, lk::P0, llanowar_elves());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, lk::P0, fortify());
    let slot = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine
        .apply(lk::P0, PlayerAction::ChooseMode(slot))
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, my_bears), (4, 2));
    assert_eq!(pt(&engine, my_elves), (3, 1));
    assert_eq!(pt(&engine, their_bears), (2, 2));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, my_bears), (2, 2));
}

#[test]
fn fortify_mode_one_pumps_toughness_only_for_your_creatures_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears(), llanowar_elves()],
        &[grizzly_bears()],
        &[fortify()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let my_elves = lk::obj(&engine, lk::P0, llanowar_elves());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, lk::P0, fortify());
    let slot = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine
        .apply(lk::P0, PlayerAction::ChooseMode(slot))
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, my_bears), (2, 4));
    assert_eq!(pt(&engine, my_elves), (1, 3));
    assert_eq!(pt(&engine, their_bears), (2, 2));
}
