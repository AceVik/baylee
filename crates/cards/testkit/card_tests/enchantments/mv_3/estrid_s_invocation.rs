//! Estrid's Invocation: a copy of an enchantment of yours that may become a
//! copy of another at every upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7f5f10ee-6428-4053-8824-3bc70420ec2c")
}

/// Answers the copy question with `original` and returns what was offered.
#[track_caller]
fn copies(e: &mut Engine<RegistryLookup>, original: ObjectId) -> Vec<ObjectId> {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    kit::aim(e, &[original], &[]);
    kit::settle(e);
    options
}

/// Only an enchantment you control is copied; the copy may be exiled at the
/// beginning of your upkeep and returns as a copy of something else.
#[test]
fn it_changes_what_it_copies_at_the_upkeep() {
    let anthem = index::GLORIOUS_ANTHEM;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[anthem, index::PRIVILEGED_POSITION, bears],
        &[anthem],
        &[card()],
        &[],
    );
    let (mine, other) = (
        kit::obj(&e, P0, anthem),
        kit::obj(&e, P0, index::PRIVILEGED_POSITION),
    );
    let bears = kit::obj(&e, P0, bears);
    assert_eq!(pt(&e, bears), (3, 3));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    let mut offered = copies(&mut e, mine);
    offered.sort_unstable();
    let mut both = vec![mine, other];
    both.sort_unstable();
    assert_eq!(offered, both, "an enchantment you control");
    let invocation = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, bears), (4, 4), "a second Anthem");

    reach_their_main_phase(&mut e, P1);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(e.state().turn.active, P0, "not at the opponent's upkeep");
    kit::yes_no(&mut e, true);
    copies(&mut e, other);
    assert_eq!(kit::zone_of(&e, invocation), Zone::Battlefield);
    assert_eq!(pt(&e, bears), (3, 3), "no Anthem any more");

    // The new copy has the ability too, and may stay what it is.
    reach_their_main_phase(&mut e, P1);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, invocation), Zone::Battlefield);
}
