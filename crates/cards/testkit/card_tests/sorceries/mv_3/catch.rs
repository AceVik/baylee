//! Catch // Release, played as either half and fused.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::cast_way;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a7df5dc0-2564-4288-bc53-59affd896f79")
}

fn here(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    kit::zone_of(e, id) == Zone::Battlefield
}

/// The mana for both halves: {1}{U}{R} and {4}{R}{W}.
fn both(e: &mut Engine<RegistryLookup>) {
    kit::float(
        e,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 2),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 5),
        ],
    );
}

#[test]
fn catch_takes_untaps_and_hastens_any_permanent_until_end_of_turn() {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre(), index::SOL_RING], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let ring = kit::obj(&e, P1, index::SOL_RING);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("only Catch can be paid for: {:?}", e.pending());
    };
    assert!(options.contains(&ring), "a permanent, not a creature");
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(ogre).unwrap().controller, P0);
    assert!(kit::attackers_offered(&mut e).contains(&ogre), "haste");
    kit::declare(&mut e, &[ogre]);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(
        e.state().object(ogre).unwrap().controller,
        P1,
        "until end of turn"
    );
}

/// The artifact creature is the artifact or the creature: with a second creature and no
/// second artifact it is the artifact, and both go.
#[test]
fn release_finds_as_many_permanents_as_there_can_be() {
    let mut e = kit::game_now(
        SEED,
        &[index::ORNITHOPTER, index::GRIZZLY_BEARS],
        &[index::ORNITHOPTER, index::SOL_RING, forest(), forest()],
        &[card()],
        &[],
    );
    let my_thopter = kit::obj(&e, P0, index::ORNITHOPTER);
    let my_bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let their_thopter = kit::obj(&e, P1, index::ORNITHOPTER);
    let their_ring = kit::obj(&e, P1, index::SOL_RING);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 4),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    // Player 1 has a creature that is an artifact as well, and an artifact: neither is
    // a choice. One of two lands is.
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P1);
    assert_eq!(options.len(), 2, "two Forests: {options:?}");
    assert!(here(&e, my_thopter), "together, after the last choice");
    kit::choose(&mut e, &options[..1]);
    kit::settle(&mut e);
    for id in [my_thopter, my_bears, their_thopter, their_ring] {
        assert!(!here(&e, id), "{id:?}");
    }
    assert!(!here(&e, options[0]) && here(&e, options[1]));
}

/// The published ruling: what Catch has taken may go to Release.
#[test]
fn fused_it_can_sacrifice_what_it_took() {
    let mut e = kit::game_now(SEED, &[], &[serra_angel(), gray_ogre()], &[card()], &[]);
    let angel = kit::obj(&e, P1, serra_angel());
    let ogre = kit::obj(&e, P1, gray_ogre());
    both(&mut e);
    cast_with_floating(&mut e, P0, card());
    cast_way(&mut e, CastModeKind::Fused);
    kit::aim(&mut e, &[angel], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::pool_total(&e, P0), 0, "both costs");
    assert!(!here(&e, angel), "the only creature of its new controller");
    assert!(!here(&e, ogre), "and the only one left to player 1");
    assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(P1)).len(), 2);
}
