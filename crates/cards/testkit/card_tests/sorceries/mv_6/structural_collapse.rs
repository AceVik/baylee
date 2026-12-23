//! Structural Collapse, played: an artifact and a land, and an artifact land is one of them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("de97ec82-d09d-440e-8c7d-a3f0fb552418")
}

fn cast(theirs: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[index::SOL_RING, forest()], theirs, &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[], &[P1]);
    e
}

fn here(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    kit::zone_of(e, id) == Zone::Battlefield
}

#[test]
fn an_artifact_land_is_sacrificed_for_one_word_only() {
    let mut e = cast(&[index::SEAT_OF_THE_SYNOD, index::SOL_RING, forest()]);
    let seat = kit::obj(&e, P1, index::SEAT_OF_THE_SYNOD);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    let land = kit::obj(&e, P1, forest());
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P1, "of their choice");
    assert_eq!(options.len(), 2, "either artifact: {options:?}");
    kit::choose(&mut e, &[seat]);
    // The Seat is spent as the artifact; the Forest is the only land left.
    kit::settle(&mut e);
    assert_eq!(
        [seat, ring, land].map(|id| here(&e, id)),
        [false, true, false]
    );
    assert_eq!(kit::life(&e, P1), 18);
    assert!(
        here(&e, kit::obj(&e, P0, index::SOL_RING)),
        "the target player's alone"
    );
}

#[test]
fn an_only_artifact_that_is_a_land_leaves_the_land_to_another() {
    let mut e = cast(&[index::SEAT_OF_THE_SYNOD, forest(), forest()]);
    let seat = kit::obj(&e, P1, index::SEAT_OF_THE_SYNOD);
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options.len(), 2, "the Seat is the artifact: {options:?}");
    assert!(!options.contains(&seat));
    kit::choose(&mut e, &options[..1]);
    kit::settle(&mut e);
    assert!(!here(&e, seat) && !here(&e, options[0]) && here(&e, options[1]));
}

/// The last land is owed to the word "land": with a second artifact the artifact land is
/// not on offer as the artifact.
#[test]
fn an_only_land_that_is_an_artifact_leaves_the_artifact_to_another() {
    let mut e = cast(&[
        index::SEAT_OF_THE_SYNOD,
        index::SOL_RING,
        index::ORNITHOPTER,
    ]);
    let seat = kit::obj(&e, P1, index::SEAT_OF_THE_SYNOD);
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options.len(), 2, "{options:?}");
    assert!(!options.contains(&seat));
    kit::choose(&mut e, &options[..1]);
    kit::settle(&mut e);
    assert!(!here(&e, seat) && !here(&e, options[0]) && here(&e, options[1]));
}

#[test]
fn with_neither_there_is_still_the_damage() {
    let mut e = cast(&[gray_ogre()]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    assert!(here(&e, kit::obj(&e, P1, gray_ogre())));
}
