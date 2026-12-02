//! `crates/cards/sets/2003/src/lgn/dreamborn_muse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dreamborn_muse() -> CardIndex {
    card_index("68d7f338-c6e7-4372-b41c-901e39e08bde")
}

/// Dreamborn Muse ({2}{U}{U} 2/2 Spirit):
/// "At the beginning of each player's upkeep, that player mills X cards,
/// where X is the number of cards in their hand."
#[test]
fn dreamborn_muse_mills_each_player_for_their_hand_size_on_their_upkeep() {
    let mut e = lk::game(
        SEED,
        &[dreamborn_muse()],
        &[],
        &[plains(), plains()],
        &[island(), island(), island()],
    );
    // Turn 1 upkeep already passed before game() stopped in P0's FirstMain:
    // P0 had 2 cards in hand on Turn 1 upkeep -> P0 milled 2 cards.
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        2,
        "Turn 1 upkeep milled P0 for their 2-card hand"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        0
    );

    // Advance to P1's main phase: P1's upkeep mills P1 for their 3-card hand.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        3,
        "P1's upkeep milled 3 cards for P1's 3-card hand"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        2
    );

    // Advance back to P0's Turn 3 main phase: P0 still had 2 cards on upkeep -> mills 2 more.
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        4,
        "P0's next upkeep milled 2 more cards"
    );
}
