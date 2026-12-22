//! `cards/creatures/mv_2/coral_fighters.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn coral_fighters() -> CardIndex {
    card_index("8a397a64-542f-43fb-bf54-27ac651e1819")
}

/// The Fighters attack player 1, who blocks with the Hill Giant or not. Stops
/// at the look question, or in the second main phase when nothing is asked.
fn attack(revision: u16, blocked: bool) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[coral_fighters()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let library = e.state().zones.list(ZoneLocation::Library(lk::P1)).clone();
    let fighters = lk::obj(&e, lk::P0, coral_fighters());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    lk::attack(&mut e, &[fighters]);
    let blocks = if blocked {
        vec![(giant, fighters)]
    } else {
        vec![]
    };
    lk::block(&mut e, &blocks);
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain
            || matches!(
                e.pending(),
                Pending::Arrange { .. } | Pending::ChooseCards { .. }
            )
    });
    (e, library)
}

/// "Whenever this creature attacks and isn't blocked, look at the top card of
/// defending player's library. You may put that card on the bottom of that
/// player's library." Its controller sees the card and may send it down or
/// leave it. Below revision 6 they could only look.
#[test]
fn coral_fighters_may_put_the_defenders_top_card_on_the_bottom() {
    for down in [true, false] {
        let (mut e, library) = attack(RULES_REVISION, false);
        let top = *library.last().unwrap();
        let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
            panic!("the look was expected, got {:?}", e.pending());
        };
        assert_eq!((player, cards), (lk::P0, vec![top]));
        let away: &[ObjectId] = if down { &[top] } else { &[] };
        e.apply(lk::P0, look_answer(&[top], away)).unwrap();
        lk::through_combat(&mut e);
        let after = e.state().zones.list(ZoneLocation::Library(lk::P1)).clone();
        assert_eq!(after.len(), library.len());
        assert_eq!(after.first() == Some(&top), down);
        assert_eq!(after.last() == Some(&top), !down);
        assert_eq!(lk::life(&e, lk::P1), 19);
    }

    let (e, library) = attack(5, false);
    let Pending::ChooseCards { options, max, .. } = e.pending() else {
        panic!("the look was expected, got {:?}", e.pending());
    };
    assert_eq!((options.last(), *max), (library.last(), 0));
}

/// "And isn't blocked": a blocked one looks at nothing.
#[test]
fn coral_fighters_does_not_look_when_it_is_blocked() {
    let (e, library) = attack(RULES_REVISION, true);
    assert_eq!(e.state().turn.phase, Phase::SecondMain, "nothing was asked");
    assert_eq!(
        *e.state().zones.list(ZoneLocation::Library(lk::P1)),
        library
    );
}
