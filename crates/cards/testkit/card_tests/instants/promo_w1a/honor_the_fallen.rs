//! `cards/sets/1999/src/mmq/honor_the_fallen.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "db557d5e-eecd-4891-90fa-c5bcb8532015"
fn honor_the_fallen() -> CardIndex {
    card_index("db557d5e-eecd-4891-90fa-c5bcb8532015")
}

/// `Honor the Fallen` ({1}{W}): exiles all creature cards from all graveyards
/// (leaving noncreature cards behind) and gains you 1 life per card exiled.
#[test]
fn honor_the_fallen_exiles_all_creatures_from_all_graveyards_and_gains_life() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SOL_RING],
        &[index::HILL_GIANT, index::SAVANNAH_LIONS, index::PLAINS],
        &[honor_the_fallen()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let ring = lk::obj(&engine, P0, index::SOL_RING);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let lions = lk::obj(&engine, P1, index::SAVANNAH_LIONS);
    let p1_plains = lk::obj(&engine, P1, index::PLAINS);

    bury(&mut engine, &[bears, ring, giant, lions, p1_plains]);
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut engine, P0, honor_the_fallen(), &[], &[]);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, giant), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, lions), Zone::Exile);
    assert_eq!(
        lk::zone_of(&engine, ring),
        Zone::Graveyard,
        "noncreature artifact stays in graveyard"
    );
    assert_eq!(
        lk::zone_of(&engine, p1_plains),
        Zone::Graveyard,
        "land card stays in graveyard"
    );
    assert_eq!(
        lk::life(&engine, P0),
        23,
        "caster gains 1 life for each of the 3 exiled creature cards"
    );
    assert_eq!(lk::life(&engine, P1), 20, "opponent gains no life");
}
