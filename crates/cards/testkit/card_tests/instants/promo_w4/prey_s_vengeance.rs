//! `cards/instants/mv_1/prey_s_vengeance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "67f6e949-14d9-4253-9d18-4004cac2f900"
fn prey_s_vengeance() -> CardIndex {
    card_index("67f6e949-14d9-4253-9d18-4004cac2f900")
}

/// Prey's Vengeance (`{G}`, Rebound): gives target creature +2/+2 until end of
/// turn, exiles itself as it resolves from hand, and rebounds for free on your
/// next upkeep before going to the graveyard.
#[test]
fn prey_s_vengeance_pumps_from_hand_and_rebounds_for_free_next_upkeep() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[prey_s_vengeance()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let spell_id = in_hand(&engine, P0, prey_s_vengeance()).expect("in hand");

    // Cast from hand -> 4/4 until end of turn, card exiled by Rebound.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut engine, P0, prey_s_vengeance(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(lk::zone_of(&engine, spell_id), Zone::Exile);

    // Pump expires on P1's turn.
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));

    // At P0's next upkeep, Rebound casts Prey's Vengeance for free from exile.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 4), "rebounded +2/+2 applied");
    assert_eq!(
        lk::zone_of(&engine, spell_id),
        Zone::Graveyard,
        "rebounded cast from exile resolves to graveyard"
    );
}
