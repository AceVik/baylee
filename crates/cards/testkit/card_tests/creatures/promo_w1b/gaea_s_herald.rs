//! `crates/cards/sets/2001/src/pls/gaea_s_herald.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gaea_s_herald() -> CardIndex {
    card_index("f21c3d22-6149-475f-ae6e-37a25ef020e5")
}

/// Gaea's Herald ({1}{G} 1/1 Elf):
/// "Creature spells can't be countered." — applies to both players' creature
/// spells while noncreature spells can still be countered.
#[test]
fn gaea_s_herald_protects_creature_spells_of_both_players_but_not_noncreatures() {
    let mut e = lk::game(
        SEED,
        &[gaea_s_herald()],
        &[island(), island(), island(), island()],
        &[index::GRIZZLY_BEARS, index::DIVINATION],
        &[counterspell(), counterspell()],
    );

    // Your creature spell cannot be countered.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::GRIZZLY_BEARS);
    counter_the_top_spell(&mut e, lk::P0, lk::P1);
    assert!(
        on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some(),
        "creature spell resolves despite Counterspell"
    );
    assert!(in_graveyard(&e, lk::P1, counterspell()).is_some());

    // Your noncreature spell CAN still be countered.
    let hand_before = hand_size(&e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, index::DIVINATION);
    // Tap only the remaining two untapped Islands for P1's second Counterspell.
    let spell = *e
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("Divination on stack");
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, lk::P1, counterspell());
    lk::aim(&mut e, &[spell], &[]);
    lk::settle(&mut e);

    assert!(
        in_graveyard(&e, lk::P0, index::DIVINATION).is_some(),
        "noncreature spell is countered normally"
    );
    assert_eq!(
        hand_size(&e, lk::P0),
        hand_before - 1,
        "Divination drew no cards"
    );

    // Symmetric: opponent's creature spell also cannot be countered.
    let mut e_opp = lk::game(
        SEED,
        &[gaea_s_herald(), island(), island()],
        &[],
        &[counterspell()],
        &[index::GRIZZLY_BEARS],
    );
    reach_their_main_phase(&mut e_opp, lk::P1);
    lk::float(
        &mut e_opp,
        lk::P1,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e_opp, lk::P1, index::GRIZZLY_BEARS);
    counter_the_top_spell(&mut e_opp, lk::P1, lk::P0);
    assert!(
        on_battlefield(&e_opp, lk::P1, index::GRIZZLY_BEARS).is_some(),
        "Gaea's Herald protects opponents' creature spells too"
    );
}
