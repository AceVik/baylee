//! Aboroth: it shrinks by the price of its upkeep, or it is given up.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("28f70f86-19a9-4811-bc10-423a05842d39")
}

/// On to the first main phase of its next turn; `pays` answers the upkeep, and
/// `None` expects no question.
#[track_caller]
fn upkeep(e: &mut Engine<RegistryLookup>, pays: Option<bool>) {
    kit::next_main(e, P1);
    let main = |e: &Engine<RegistryLookup>| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    };
    pass_until(e, |e| {
        main(e) || matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let asked = matches!(e.pending(), Pending::ChooseCastMode { .. });
    assert_eq!(asked, pays.is_some());
    if let Some(pays) = pays {
        e.apply(P0, PlayerAction::ChooseMode(usize::from(!pays)))
            .unwrap();
        pass_until(e, main);
    }
}

/// "Cumulative upkeep—Put a -1/-1 counter on this creature": one, then two
/// more, then three more, and the fourth price is more than it can bear
/// (CR 702.24a).
#[test]
fn each_upkeep_costs_one_counter_more() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let aboroth = kit::obj(&e, P0, card());
    for left in [8, 6, 3] {
        upkeep(&mut e, Some(true));
        assert_eq!(pt(&e, aboroth), (left, left));
    }
    upkeep(&mut e, Some(true));
    assert_eq!(kit::zone_of(&e, aboroth), Zone::Graveyard);
}

/// "Sacrifice it unless you pay": the counter need not be put.
#[test]
fn it_may_be_given_up_instead() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let aboroth = kit::obj(&e, P0, card());
    upkeep(&mut e, Some(false));
    assert_eq!(kit::zone_of(&e, aboroth), Zone::Graveyard);
}

/// Until rules revision 5 the counters came unasked (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_does_not_ask() {
    let mut e = kit::game_at(5, SEED, &[card()], &[], &[], &[]);
    let aboroth = kit::obj(&e, P0, card());
    for left in [8, 6, 3] {
        upkeep(&mut e, None);
        assert_eq!(pt(&e, aboroth), (left, left));
    }
}
