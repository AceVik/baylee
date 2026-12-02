//! `crates/cards/sets/2000/src/nem/arc_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn arc_mage() -> CardIndex {
    card_index("011bb6cc-f1a1-4790-befc-373acabf63b8")
}

/// Arc Mage ({2}{R} 2/2 Human Spellshaper):
/// "{2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you
/// choose among one or two targets."
#[test]
fn arc_mage_divides_two_damage_across_one_or_two_targets_and_requires_discard() {
    // Empty hand: cannot activate even with {2}{R} floating.
    let mut e_empty = lk::game(SEED, &[arc_mage()], &[], &[], &[]);
    lk::float(
        &mut e_empty,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    assert!(
        !lk::offered(&e_empty, arc_mage(), lk::P0, 0),
        "Arc Mage cannot be activated with an empty hand"
    );

    // Split 1 + 1 between a 1/1 creature and opponent.
    let mut e_two = lk::game(
        SEED,
        &[arc_mage()],
        &[index::SUNTAIL_HAWK],
        &[forest()],
        &[],
    );
    let mage = lk::obj(&e_two, lk::P0, arc_mage());
    let hawk = lk::obj(&e_two, lk::P1, index::SUNTAIL_HAWK);
    let fodder = in_hand(&e_two, lk::P0, forest()).expect("discard fodder in hand");

    lk::float(
        &mut e_two,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e_two, lk::P0, arc_mage(), 0);
    lk::aim(&mut e_two, &[hawk], &[lk::P1]);
    assert!(
        matches!(
            e_two.pending(),
            Pending::ChooseNumber { min: 1, max: 1, .. }
        ),
        "dividing 2 across 2 targets asks for first share, got {:?}",
        e_two.pending()
    );
    e_two.apply(lk::P0, PlayerAction::ChooseNumber(1)).unwrap();
    assert!(
        matches!(e_two.pending(), Pending::ChooseCards { .. }),
        "expected discard cost choice, got {:?}",
        e_two.pending()
    );
    e_two
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![fodder],
            },
        )
        .unwrap();
    assert!(lk::tapped(&e_two, mage));
    lk::settle(&mut e_two);

    assert!(in_graveyard(&e_two, lk::P1, index::SUNTAIL_HAWK).is_some());
    assert_eq!(lk::life(&e_two, lk::P1), 19);
    assert!(in_graveyard(&e_two, lk::P0, forest()).is_some());

    // All 2 damage to a single 2/2 creature (no division question needed).
    let mut e_one = lk::game(
        SEED,
        &[arc_mage()],
        &[index::GRIZZLY_BEARS],
        &[forest()],
        &[],
    );
    let bears = lk::obj(&e_one, lk::P1, index::GRIZZLY_BEARS);
    let fodder_one = in_hand(&e_one, lk::P0, forest()).expect("discard fodder in hand");

    lk::float(
        &mut e_one,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e_one, lk::P0, arc_mage(), 0);
    lk::aim(&mut e_one, &[bears], &[]);
    assert!(
        matches!(e_one.pending(), Pending::ChooseCards { .. }),
        "single target skips division and asks discard cost, got {:?}",
        e_one.pending()
    );
    e_one
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![fodder_one],
            },
        )
        .unwrap();
    lk::settle(&mut e_one);

    assert!(in_graveyard(&e_one, lk::P1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(lk::life(&e_one, lk::P1), 20);
}
