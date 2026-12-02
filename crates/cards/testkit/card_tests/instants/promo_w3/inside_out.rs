//! `cards/instants/mv_2/inside_out.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "623d9db1-a3af-4a1c-9643-975de364e073"
fn inside_out() -> CardIndex {
    card_index("623d9db1-a3af-4a1c-9643-975de364e073")
}

/// Inside Out (`{1}{U/R}`): switches target creature's power and toughness
/// until end of turn (killing a 0-power creature via 0 toughness) and draws a
/// card.
#[test]
fn inside_out_switches_pt_uot_kills_zero_power_creature_and_draws() {
    let mut engine = lk::game(
        SEED,
        &[index::CRAW_WURM],
        &[index::WALL_OF_STONE],
        &[inside_out(), inside_out()],
        &[],
    );
    let wurm = lk::obj(&engine, P0, index::CRAW_WURM);
    let wall = lk::obj(&engine, P1, index::WALL_OF_STONE);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(P0)).len();

    // Paid with blue mana: 6/4 Craw Wurm becomes 4/6 until end of turn, draws 1.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, inside_out(), &[wurm], &[]);
    assert_eq!(pt(&engine, wurm), (4, 6));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand_before,
        "spent 1 card and drew 1 card"
    );

    // Paid with red mana: 0/8 Wall of Stone becomes 8/0 and dies to SBA, draws 1.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut engine, P0, inside_out(), &[wall], &[]);
    assert_eq!(lk::zone_of(&engine, wall), Zone::Graveyard);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand_before
    );

    // Craw Wurm reverts to 6/4 next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, wurm), (6, 4));
}
