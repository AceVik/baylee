//! Hokori, Dust Drinker: lands stay tapped, and each upkeep its player untaps
//! one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d2aaf485-8c74-4a27-b80b-f600c20d8b9c")
}

/// "Lands don't untap during their controllers' untap steps. At the beginning
/// of each player's upkeep, that player untaps a land they control."
#[test]
fn each_player_untaps_one_land_in_their_upkeep() {
    let forest = index::FOREST;
    let mut e = kit::game_now(SEED, &[card(), forest, forest], &[forest, forest], &[], &[]);
    let lands = [
        all_on_battlefield(&e, P0, forest),
        all_on_battlefield(&e, P1, forest),
    ];
    for id in lands.concat() {
        e.dev_state_mut(P0)
            .expect("the harness may set up")
            .object_mut(id)
            .unwrap()
            .status
            .insert(Status::TAPPED);
    }
    for (seat, own) in [(P1, &lands[1]), (P0, &lands[0])] {
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!((asked, &options, e.state().turn.active), (seat, own, seat));
        assert!(
            own.iter().all(|&id| kit::tapped(&e, id)),
            "nothing untapped by itself"
        );
        kit::choose(&mut e, &own[1..]);
        kit::settle(&mut e);
        assert!(kit::tapped(&e, own[0]) && !kit::tapped(&e, own[1]));
    }
}
