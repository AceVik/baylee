//! `cards/creatures/lgn/root_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn root_sliver() -> CardIndex {
    card_index("cb752313-dc7f-47fc-9077-9e3298e8f5fb")
}

/// Root Sliver ({3}{G} 2/2 Sliver):
/// "This spell can't be countered."
/// "Sliver spells can't be countered."
#[test]
fn root_sliver_and_other_sliver_spells_cannot_be_countered() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[root_sliver(), muscle_sliver()],
        &[counterspell(), counterspell()],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, root_sliver());
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1),
    );
    let root_spell = on_stack(&e, root_sliver()).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut e, lk::P1, counterspell(), &[root_spell], &[]);

    let root = lk::obj(&e, lk::P0, root_sliver());
    assert_eq!(pt(&e, root), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, muscle_sliver());
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1),
    );
    let muscle_spell = on_stack(&e, muscle_sliver()).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut e, lk::P1, counterspell(), &[muscle_spell], &[]);

    assert!(on_battlefield(&e, lk::P0, muscle_sliver()).is_some());
    assert_eq!(pt(&e, root), (3, 3));
}
