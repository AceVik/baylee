//! Beastie Beatdown: a one-sided fight, stronger with delirium.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3da5fbe2-e47b-4a1d-9e73-393f37314fa3")
}

/// Casts it with Grizzly Bears at Serra Angel, `buried` in the graveyard.
#[track_caller]
fn beat_down(buried: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut hand = buried.to_vec();
    hand.push(card());
    let mut e = kit::game_now(SEED, &[bears], &[angel], &hand, &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, angel));
    for c in buried {
        kit::into_graveyard(&mut e, P0, *c);
    }
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[mine], &[]);
    kit::aim(&mut e, &[theirs], &[]);
    kit::settle(&mut e);
    (e, mine, theirs)
}

/// "Delirium — If there are four or more card types among cards in your
/// graveyard, put two +1/+1 counters on the creature you control." The
/// counters are there before the damage is dealt.
#[test]
fn delirium_makes_it_deadly() {
    let four = [
        index::LLANOWAR_ELVES,
        index::LIGHTNING_BOLT,
        index::BONESPLITTER,
        index::FOREST,
    ];
    let (e, mine, theirs) = beat_down(&four);
    assert_eq!(pt(&e, mine), (4, 4));
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, mine), 0, "nothing is dealt back");
}

#[test]
fn three_types_leave_the_bears_small() {
    let three = [index::LLANOWAR_ELVES, index::LIGHTNING_BOLT, index::FOREST];
    let (e, mine, theirs) = beat_down(&three);
    assert_eq!(pt(&e, mine), (2, 2));
    assert_eq!(kit::damage_on(&e, theirs), 2);
}
