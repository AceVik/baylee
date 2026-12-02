//! `cards/instants/mv_1/twisted_image.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "4a40cee1-fc09-4f97-aef8-440778d8c0ca"
fn twisted_image() -> CardIndex {
    card_index("4a40cee1-fc09-4f97-aef8-440778d8c0ca")
}

/// Twisted Image (`{U}`): switches target creature's power and toughness until
/// end of turn (killing a 0-power creature via 0 toughness) and draws a card.
#[test]
fn twisted_image_switches_pt_kills_zero_power_and_draws() {
    let mut engine = lk::game(
        SEED,
        &[index::CRAW_WURM],
        &[index::WALL_OF_STONE],
        &[twisted_image(), twisted_image()],
        &[],
    );
    let wurm = lk::obj(&engine, P0, index::CRAW_WURM);
    let wall = lk::obj(&engine, P1, index::WALL_OF_STONE);
    let lib_before = library_size(&engine, P0);

    // 6/4 Craw Wurm -> 4/6 until end of turn, draws 1.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, twisted_image(), &[wurm], &[]);
    assert_eq!(pt(&engine, wurm), (4, 6));
    assert_eq!(library_size(&engine, P0), lib_before - 1);

    // 0/8 Wall of Stone -> 8/0 dies to SBA, draws 1.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, twisted_image(), &[wall], &[]);
    assert_eq!(lk::zone_of(&engine, wall), Zone::Graveyard);
    assert_eq!(library_size(&engine, P0), lib_before - 2);

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, wurm), (6, 4));
}
