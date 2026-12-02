//! `dis/cytoplast_root_kin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn cytoplast_root_kin() -> CardIndex {
    card_index("c9ed4397-e7b7-469c-94e3-8fc70d88664f")
}

/// Graft 4 enters with four +1/+1 counters, ETB puts a +1/+1 counter on each other
/// creature you control that already has one, and `{2}` moves a +1/+1 counter onto it.
#[test]
fn cytoplast_root_kin_boosts_countered_creatures_and_moves_counters() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_REBORN, scathe_zombies()],
        &[],
        &[grizzly_bears(), cytoplast_root_kin(), llanowar_elves()],
        &[],
    );
    let zombies = lk::obj(&e, lk::P0, scathe_zombies());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 7)]);
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);

    lk::cast_at(&mut e, lk::P0, cytoplast_root_kin(), &[], &[]);
    let root = lk::obj(&e, lk::P0, cytoplast_root_kin());
    assert_eq!(counters_on(&e, root, CounterKind::P1P1), 4);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 2);
    assert_eq!(
        counters_on(&e, zombies, CounterKind::P1P1),
        0,
        "creature without a +1/+1 counter does not get one"
    );

    // Move a +1/+1 counter from Bear onto Root-Kin.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    lk::use_ability(&mut e, lk::P0, cytoplast_root_kin(), 2, &[bear], &[]);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, root, CounterKind::P1P1), 5);

    // Graft onto entering Llanowar Elves.
    cast_with_floating(&mut e, lk::P0, llanowar_elves());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    assert_eq!(counters_on(&e, elf, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, root, CounterKind::P1P1), 4);
}
