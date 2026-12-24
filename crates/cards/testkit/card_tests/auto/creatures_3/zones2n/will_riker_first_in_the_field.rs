//! Will Riker, First in the Field (TRK), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "At the beginning of combat on your turn, reveal cards from the top of your
/// library until you reveal two land cards. Put those land cards onto the
/// battlefield and the rest on the bottom of your library in a random order.
/// Sacrifice those lands at the beginning of your next end step."
#[test]
fn riker_lends_two_lands_until_the_end_step() {
    let board = [index::WILL_RIKER_FIRST_IN_THE_FIELD, forest()];
    let mut e = kit::table_now(SEED, &[(&board, &[index::DIVINATION]), (&[], &[])]);
    let own = lk::obj(&e, lk::P0, forest());
    let sorcery = lk::put_on_top(&mut e, lk::P0, index::DIVINATION);
    let top = lk::top_of(&e, lk::P0, 4);
    kit::second_main(&mut e);
    for land in &top[1..3] {
        assert_eq!(lk::zone_of(&e, *land), Zone::Battlefield);
        assert!(!lk::tapped(&e, *land));
    }
    assert_eq!(kit::library(&e, lk::P0)[0], sorcery);
    assert_eq!(lk::top_of(&e, lk::P0, 1), top[3..]);
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    for land in &top[1..3] {
        assert_eq!(lk::zone_of(&e, *land), Zone::Graveyard);
    }
    assert_eq!(lk::zone_of(&e, own), Zone::Battlefield, "only those lands");
    let library = kit::library(&e, lk::P0).len();
    kit::second_main(&mut e);
    assert_eq!(kit::library(&e, lk::P0).len(), library, "on your turn");
}

/// "Sacrifice those lands" is one ability about both (CR 603.7), so one
/// answer to it saves both.
///
/// `COMPAT(rules_revision 7)`: below it there was one for each land.
#[test]
fn riker_has_one_ability_for_both_lands() {
    for (revision, abilities) in [(6, 2), (baylee_core::preset::RULES_REVISION, 1)] {
        let mut e = kit::table_at(
            revision,
            SEED,
            &[(&[index::WILL_RIKER_FIRST_IN_THE_FIELD], &[]), (&[], &[])],
        );
        kit::second_main(&mut e);
        let lands = |e: &Engine<RegistryLookup>| {
            let battlefield = e.state().zones.list(ZoneLocation::Battlefield);
            battlefield.len() - 1
        };
        assert_eq!(lands(&e), 2, "Riker and two lands, revision {revision}");
        pass_until(&mut e, |e| !e.state().zones.stack_is_empty());
        assert_eq!(
            e.state().zones.list(ZoneLocation::Stack).len(),
            abilities,
            "revision {revision}"
        );
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        assert_eq!(lands(&e), 0, "revision {revision}");
    }
}
