//! The Millennium Calendar, played: it counts what untaps in your untap step, doubles, and ends the game at a thousand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1f250443-8d5e-46c9-920e-8e9373780e32")
}

#[test]
fn it_counts_the_permanents_you_untap_and_doubles() {
    let mut e = kit::game_now(
        SEED,
        &[card(), llanowar_elves(), forest(), forest(), gray_ogre()],
        &[forest()],
        &[],
        &[],
    );
    let calendar = kit::obj(&e, P0, card());
    let time = baylee_cards_dsl::CounterKind::Time;
    let elves = kit::obj(&e, P0, llanowar_elves());
    e.apply(P0, PlayerAction::ActivateManaAbility { source: elves })
        .unwrap();
    for land in lands_of(&e, P0) {
        e.apply(P0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(counters_on(&e, calendar, time), 0, "twice nothing");
    kit::next_main(&mut e, P0);
    assert_eq!(
        counters_on(&e, calendar, time),
        4,
        "the Elves, two lands and the Calendar"
    );
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(counters_on(&e, calendar, time), 8);
}

#[test]
fn a_thousand_counters_end_the_game() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let calendar = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, calendar, baylee_cards_dsl::CounterKind::Time, 500);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P0, card(), 1);
    for _ in 0..12 {
        if !matches!(e.pending(), Pending::Priority { .. }) {
            break;
        }
        kit::pass_once(&mut e);
    }
    assert!(
        matches!(e.pending(), Pending::GameOver(_)),
        "{:?}",
        e.pending()
    );
    assert_eq!(kit::life(&e, P1), -980);
    assert_eq!(kit::zone_of(&e, calendar), Zone::Graveyard);
}
