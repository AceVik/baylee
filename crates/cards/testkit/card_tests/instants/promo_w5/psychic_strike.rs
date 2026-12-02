//! `sets/2013/src/gtc/psychic_strike.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn psychic_strike() -> CardIndex {
    card_index("17694111-5623-48b3-8c54-c383418e8d2b")
}

/// Psychic Strike (`17694111-5623-48b3-8c54-c383418e8d2b`) — {1}{U}{B} Instant:
/// "Counter target spell. Its controller mills two cards."
#[test]
fn psychic_strike_counters_spell_and_mills_its_controller_for_two() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[psychic_strike()],
        &[index::GRIZZLY_BEARS],
    );
    reach_their_main_phase(&mut e, P1);
    let lib_before = e.state().zones.list(ZoneLocation::Library(P1)).len();
    let gy_before = e.state().zones.list(ZoneLocation::Graveyard(P1)).len();

    lk::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    lk::announce(&mut e, P1, index::GRIZZLY_BEARS, 0, 0, &[], &[]);
    let bears = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    lk::cast_at(&mut e, P0, psychic_strike(), &[bears], &[]);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard, "spell countered");
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(P1)).len(),
        lib_before - 2,
        "controller mills two cards"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(P1)).len(),
        gy_before + 3,
        "countered spell plus two milled cards"
    );
}
