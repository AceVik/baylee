//! Chatterfang, Squirrel General (MH2), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn chatterfang() -> CardIndex {
    card_index("f15b3b76-d38a-48db-bb44-3296183c8641")
}

/// The board of `revision` after a Raise the Alarm of `seat`: how many
/// Soldiers and how many Squirrels that player controls.
fn after_an_alarm(revision: u16, seat: PlayerId) -> (usize, usize) {
    let hand = [index::RAISE_THE_ALARM];
    let (mine, theirs): (&[CardIndex], &[CardIndex]) = if seat == lk::P0 {
        (&hand, &[])
    } else {
        (&[], &hand)
    };
    let mut e = lk::game_at_with(revision, SEED, &[chatterfang()], &[], mine, theirs, |e| {
        panic!("nothing asks before the main phase: {:?}", e.pending())
    });
    if seat == lk::P1 {
        lk::pass_once(&mut e);
    }
    lk::float(&mut e, seat, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, seat, index::RAISE_THE_ALARM, &[], &[]);
    let named = |name: &str| {
        let list = e.state().zones.list(ZoneLocation::Battlefield);
        list.iter()
            .filter_map(|id| e.state().object(*id))
            .filter(|o| o.card.is_none() && o.controller == seat)
            .filter(|o| e.state().names.get(o.characteristics().name) == name)
            .count()
    };
    (named("Soldier"), named("Squirrel"))
}

/// "If one or more tokens would be created under your control, those tokens
/// plus that many 1/1 green Squirrel creature tokens are created instead."
#[test]
fn chatterfang_adds_a_squirrel_for_every_token_of_yours() {
    assert_eq!(after_an_alarm(RULES_REVISION, lk::P0), (2, 2));
    assert_eq!(after_an_alarm(RULES_REVISION, lk::P1), (2, 0), "theirs");
}

/// `COMPAT(rules_revision 6)`: a record from before the fix adds one.
#[test]
fn chatterfang_added_one_squirrel_below_revision_6() {
    assert_eq!(after_an_alarm(5, lk::P0), (2, 1));
}
