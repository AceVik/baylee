//! `sets/2013/src/ths/coordinated_assault.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn coordinated_assault() -> CardIndex {
    card_index("ba14843d-6b7f-4e3d-b5ba-fc573fa8bf50")
}

/// Coordinated Assault (`ba14843d-6b7f-4e3d-b5ba-fc573fa8bf50`) — {R} Instant:
/// "Up to two target creatures each get +1/+0 and gain first strike until end of turn."
#[test]
fn coordinated_assault_pumps_two_creatures_and_first_strike_wins_combat() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[coordinated_assault()],
        &[],
    );
    let p0_bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let p0_lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let p1_giant = lk::obj(&e, P1, index::HILL_GIANT);
    let p1_bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);

    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(
        &mut e,
        P0,
        coordinated_assault(),
        &[p0_bears, p0_lions],
        &[],
    );

    assert_eq!(
        e.state().object(p0_bears).unwrap().characteristics().power,
        Some(3)
    );
    assert_eq!(
        e.state().object(p0_lions).unwrap().characteristics().power,
        Some(3)
    );
    assert!(
        e.state()
            .object(p0_bears)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FIRST_STRIKE)
    );

    lk::attack(&mut e, &[p0_bears, p0_lions]);
    lk::block(&mut e, &[(p1_giant, p0_bears), (p1_bears, p0_lions)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, p1_giant), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, p1_bears), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, p0_bears),
        Zone::Battlefield,
        "first strike spares Bears"
    );
    assert_eq!(
        lk::zone_of(&e, p0_lions),
        Zone::Battlefield,
        "first strike spares Lions"
    );
}
