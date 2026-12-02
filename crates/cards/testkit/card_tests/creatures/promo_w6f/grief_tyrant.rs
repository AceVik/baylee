//! `cards/creatures/promo_w6f/grief_tyrant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn grief_tyrant() -> CardIndex {
    card_index("ce855b35-4a31-4e42-9dbc-fea8d244fbe0")
}

fn wall_of_stone() -> CardIndex {
    card_index("cd4cadb4-3156-49bd-b36e-12ba5c85938b")
}

/// Grief Tyrant ({5}{B/R} 8/8 Horror):
/// "This creature enters with four -1/-1 counters on it."
/// "When this creature dies, put a -1/-1 counter on target creature for each
/// -1/-1 counter on this creature."
#[test]
fn grief_tyrant_enters_with_four_counters_and_passes_them_on_when_it_dies() {
    let mut e = lk::game(
        SEED,
        &[],
        &[wall_of_stone()],
        &[grief_tyrant(), vindicate()],
        &[],
    );
    let wall = lk::obj(&e, lk::P1, wall_of_stone());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 5), (ManaColor::Black, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grief_tyrant());
    lk::settle(&mut e);

    let tyrant = lk::obj(&e, lk::P0, grief_tyrant());
    assert_eq!(counters_on(&e, tyrant, CounterKind::M1M1), 4);
    assert_eq!(pt(&e, tyrant), (4, 4));

    // Destroy Grief Tyrant: death trigger puts 4 -1/-1 counters on target creature.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, vindicate());
    lk::aim(&mut e, &[tyrant], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[wall], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, tyrant), Zone::Graveyard);
    assert_eq!(counters_on(&e, wall, CounterKind::M1M1), 4);
    assert_eq!(pt(&e, wall), (-4, 4));
}
