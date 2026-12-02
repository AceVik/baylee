//! `cards/instants/mv_3/staggershock.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "056c3b7d-b603-40b8-8404-18c2eb7e7129"
fn staggershock() -> CardIndex {
    card_index("056c3b7d-b603-40b8-8404-18c2eb7e7129")
}

/// Staggershock (`{2}{R}`, Rebound): deals 2 damage to any target, exiles
/// itself on resolution from hand, and rebounds for free at your next upkeep
/// for 2 more damage before going to the graveyard.
#[test]
fn staggershock_deals_two_from_hand_and_rebounds_for_two_more() {
    let mut engine = lk::game(SEED, &[], &[], &[staggershock()], &[]);
    let spell_id = in_hand(&engine, P0, staggershock()).expect("in hand");

    // Cast from hand targeting P1 (20 -> 18) -> exiled via Rebound.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, P0, staggershock(), &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 18);
    assert_eq!(lk::zone_of(&engine, spell_id), Zone::Exile);

    // Advance past P1's turn to P0's next upkeep -> Rebound free cast!
    reach_their_main_phase(&mut engine, P1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(
        lk::life(&engine, P1),
        16,
        "rebounded Staggershock dealt 2 more"
    );
    assert_eq!(
        lk::zone_of(&engine, spell_id),
        Zone::Graveyard,
        "rebounded cast from exile goes to graveyard"
    );
}
