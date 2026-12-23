//! Rising Waters: the untap step passes the lands by, each upkeep gives one back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d4cbf380-1a05-48ea-9187-de931b00866d")
}

/// "Lands don't untap during their controllers' untap steps. At the beginning of each player's
/// upkeep, that player untaps a land they control."
#[test]
fn each_upkeep_untaps_one_land_of_that_players_choice() {
    let mut e = kit::game_now(
        SEED,
        &[card(), island(), island()],
        &[swamp(), swamp()],
        &[],
        &[],
    );
    tap_all_mana(&mut e, P0);
    let mine = all_on_battlefield(&e, P0, island());
    let theirs = all_on_battlefield(&e, P1, swamp());

    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!(asked, P1, "their upkeep, their choice");
    assert_eq!(options.len(), 2);
    assert!(theirs.iter().all(|land| options.contains(land)));
    kit::choose(&mut e, &theirs[..1]);

    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!(asked, P0);
    assert!(mine.iter().all(|land| options.contains(land)));
    assert!(mine.iter().all(|land| kit::tapped(&e, *land)));
    kit::choose(&mut e, &mine[1..]);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, mine[0]), "one land and no more");
    assert!(!kit::tapped(&e, mine[1]));
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
