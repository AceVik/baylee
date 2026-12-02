//! `cards/instants/mv_3/hysterical_blindness.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "705531b3-77cc-4d1f-851b-45e03c029991"
fn hysterical_blindness() -> CardIndex {
    card_index("705531b3-77cc-4d1f-851b-45e03c029991")
}

/// Hysterical Blindness (`{2}{U}`): gives creatures your opponents control
/// -4/-0 until end of turn without affecting your creatures, reverting after
/// cleanup.
#[test]
fn hysterical_blindness_shrinks_only_opponents_creatures_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[index::SERRA_ANGEL],
        &[index::CRAW_WURM, index::OBSIANUS_GOLEM],
        &[hysterical_blindness()],
        &[],
    );
    let angel = lk::obj(&engine, P0, index::SERRA_ANGEL);
    let wurm = lk::obj(&engine, P1, index::CRAW_WURM);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, hysterical_blindness());
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, angel), (4, 4), "your creature unaffected");
    assert_eq!(pt(&engine, wurm), (2, 4));
    assert_eq!(pt(&engine, golem), (0, 6));

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, wurm), (6, 4));
    assert_eq!(pt(&engine, golem), (4, 6));
}
