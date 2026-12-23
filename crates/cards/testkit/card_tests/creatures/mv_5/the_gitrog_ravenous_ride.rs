//! The Gitrog, Ravenous Ride: the rider is eaten for cards and lands.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7739311a-682b-48a6-8db2-c07f44141751")
}

/// The Bears that saddled it are worth two cards and up to two tapped lands.
#[test]
fn a_rider_is_eaten_for_cards_and_lands() {
    let board = [card(), index::GRIZZLY_BEARS, index::HILL_GIANT];
    let lands = [index::FOREST, index::SWAMP, index::ISLAND];
    let mut e = kit::game_now(SEED, &board, &[], &lands, &[]);
    let [frog, bears, giant] = board.map(|c| kit::obj(&e, P0, c));
    let lands = lands.map(|c| in_hand(&e, P0, c).expect("in hand"));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    kit::attack(&mut e, &[frog]);
    kit::block(&mut e, &[]);
    pass_until(&mut e, |e| kit::life(e, P1) < 20);
    let (chooser, offered) = {
        while matches!(
            e.pending(),
            Pending::YesNo { .. } | Pending::Priority { .. }
        ) {
            if matches!(e.pending(), Pending::YesNo { .. }) {
                kit::yes_no(&mut e, true);
            } else {
                kit::pass_once(&mut e);
            }
        }
        kit::card_choice(&mut e)
    };
    let lands_asked = if offered == vec![bears] {
        kit::choose(&mut e, &[bears]);
        kit::card_choice(&mut e).1
    } else {
        offered
    };
    assert_eq!(chooser, P0);
    assert!(lands.iter().all(|land| lands_asked.contains(land)));
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(
        kit::zone_of(&e, giant),
        Zone::Battlefield,
        "it never saddled"
    );
    assert_eq!(kit::cards_in_hand(&e, P0), 5, "two cards drawn");
    kit::choose(&mut e, &lands[..2]);
    kit::settle(&mut e);
    assert!(lands[..2].iter().all(|&land| kit::tapped(&e, land)));
    assert_eq!(kit::zone_of(&e, lands[2]), Zone::Hand);
}
