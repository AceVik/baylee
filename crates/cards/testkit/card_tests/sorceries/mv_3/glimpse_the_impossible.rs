//! Glimpse the Impossible: three cards for a turn, and a Spawn for each one
//! that was not played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7b70696e-b09e-4bc9-8438-d31075d78c0c")
}

/// "If any of those cards remain exiled, put them into your graveyard, then
/// create a 0/1 colorless Eldrazi Spawn creature token for each card put into
/// your graveyard this way."
#[test]
fn the_cards_left_over_become_spawn() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let top = kit::top_of(&e, P0, 3);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    for id in &top {
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile);
    }
    e.apply(P0, PlayerAction::PlayLand { card: top[0] })
        .unwrap();
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::zone_of(&e, top[0]), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, top[1]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, top[2]), Zone::Graveyard);
    let made = tokens_of(&e, P0);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|id| pt(&e, *id) == (0, 1)));
}
