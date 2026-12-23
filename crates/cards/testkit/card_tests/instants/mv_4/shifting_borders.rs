//! Shifting Borders: two lands change hands, cast or spliced onto an Arcane
//! spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b377f717-d0c2-4db5-aba2-fa4bfa35de0f")
}

/// Answers the two target questions with one land each and resolves.
#[track_caller]
fn exchanged(e: &mut Engine<RegistryLookup>, one: ObjectId, other: ObjectId) {
    kit::aim(e, &[one], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("the second land: {:?}", e.pending());
    };
    assert!(!options.contains(&one), "two lands: {options:?}");
    kit::aim(e, &[other], &[]);
    kit::settle(e);
}

/// "Exchange control of two target lands."
#[test]
fn two_lands_change_controllers() {
    let (island, swamp) = (index::ISLAND, index::SWAMP);
    let mut e = kit::game_now(SEED, &[island], &[swamp], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, island), kit::obj(&e, P1, swamp));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    exchanged(&mut e, mine, theirs);
    assert_eq!(on_battlefield(&e, P0, swamp), Some(theirs));
    assert_eq!(on_battlefield(&e, P1, island), Some(mine));
}

/// "Splice onto Arcane {3}{U}"
#[test]
fn spliced_it_exchanges_the_lands_and_stays_in_hand() {
    let (island, swamp, haze) = (index::ISLAND, index::SWAMP, index::ETHEREAL_HAZE);
    let mut e = kit::game_now(SEED, &[island], &[swamp], &[card(), haze], &[]);
    let borders = in_hand(&e, P0, card()).unwrap();
    let (mine, theirs) = (kit::obj(&e, P0, island), kit::obj(&e, P1, swamp));
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, haze);
    assert!(
        matches!(e.pending(), Pending::ChooseCards { options, .. } if options.contains(&borders)),
        "{:?}",
        e.pending()
    );
    kit::choose(&mut e, &[borders]);
    exchanged(&mut e, mine, theirs);
    assert_eq!(on_battlefield(&e, P0, swamp), Some(theirs));
    assert_eq!(on_battlefield(&e, P1, island), Some(mine));
    assert_eq!(kit::zone_of(&e, borders), Zone::Hand);
}
