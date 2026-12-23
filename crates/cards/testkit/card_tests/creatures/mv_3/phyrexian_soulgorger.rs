//! Phyrexian Soulgorger: it eats one more creature each upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::AGE;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b6e36e77-0cea-4b7a-b968-774b1e74a992")
}

/// Walks to the question of player 0's next upkeep and pays, or does not.
#[track_caller]
fn pay_or_not(e: &mut Engine<RegistryLookup>, pay: bool) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, e.state().turn.active), (P0, P0));
    assert_eq!(options.len(), 2, "{options:?}");
    e.apply(P0, PlayerAction::ChooseMode(usize::from(!pay)))
        .unwrap();
}

/// "Cumulative upkeep—Sacrifice a creature."
#[test]
fn it_wants_one_creature_and_then_two() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears, bears, bears], &[], &[], &[]);
    let gorger = kit::obj(&e, P0, card());
    let food = all_on_battlefield(&e, P0, bears);
    pay_or_not(&mut e, true);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P0, 4), "itself is a creature too");
    kit::choose(&mut e, &food[..1]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, food[0]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, gorger), Zone::Battlefield);
    assert_eq!(counters_on(&e, gorger, AGE), 1);

    pay_or_not(&mut e, true);
    kit::card_choice(&mut e);
    assert!(
        matches!(e.pending(), Pending::ChooseCards { min: 2, max: 2, .. }),
        "{:?}",
        e.pending()
    );
    kit::choose(&mut e, &[food[1], gorger]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, food[1]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, gorger), Zone::Graveyard);
}

#[test]
fn unpaid_only_it_is_sacrificed() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[], &[]);
    let gorger = kit::obj(&e, P0, card());
    pay_or_not(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, gorger), Zone::Graveyard);
    assert!(on_battlefield(&e, P0, bears).is_some());
}
