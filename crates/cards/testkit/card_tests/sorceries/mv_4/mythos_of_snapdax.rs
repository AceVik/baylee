//! Mythos of Snapdax, played with and without {B}{R}.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4b0b4d16-1d2b-497e-a1ae-bfb89eece665")
}

const MINE: [CardIndex; 3] = [index::GRIZZLY_BEARS, index::HILL_GIANT, index::ORNITHOPTER];
const THEIRS: [CardIndex; 4] = [
    index::SOL_RING,
    index::ORNITHOPTER,
    index::GRIZZLY_BEARS,
    index::SERRA_ANGEL,
];

fn cast(mana: &[(ManaColor, u32)]) -> (Engine<RegistryLookup>, [ObjectId; 3], [ObjectId; 4]) {
    let mut mine = MINE.to_vec();
    mine.push(forest());
    let mut theirs = THEIRS.to_vec();
    theirs.push(forest());
    let mut e = kit::game_now(SEED, &mine, &theirs, &[card()], &[]);
    let my = MINE.map(|c| kit::obj(&e, P0, c));
    let their = THEIRS.map(|c| kit::obj(&e, P1, c));
    kit::float(&mut e, P0, mana);
    cast_with_floating(&mut e, P0, card());
    (e, my, their)
}

fn here(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    kit::zone_of(e, id) == Zone::Battlefield
}

/// One artifact creature may be kept as both, and lands are never in question.
#[test]
fn each_player_keeps_one_of_each_kind() {
    let (mut e, [bears, giant, thopter], [ring, bird, cub, angel]) = cast(&[(ManaColor::White, 4)]);
    // Player 0's only artifact is kept without a question.
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(
        options.len(),
        3,
        "the creatures, the artifact creature again: {options:?}"
    );
    kit::choose(&mut e, &[thopter]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P1);
    assert_eq!(options.len(), 2, "two artifacts: {options:?}");
    assert!(here(&e, bears), "nothing goes before the last choice");
    kit::choose(&mut e, &[ring]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P1);
    assert_eq!(options.len(), 3);
    kit::choose(&mut e, &[angel]);
    kit::settle(&mut e);
    assert_eq!(
        [bears, giant, thopter].map(|id| here(&e, id)),
        [false, false, true]
    );
    assert_eq!(
        [ring, bird, cub, angel].map(|id| here(&e, id)),
        [true, false, false, true]
    );
    assert!(here(&e, kit::obj(&e, P0, forest())));
    assert!(here(&e, kit::obj(&e, P1, forest())));
}

#[test]
fn with_black_and_red_its_caster_chooses_for_everybody() {
    let (mut e, [bears, giant, thopter], [ring, bird, cub, angel]) = cast(&[
        (ManaColor::White, 2),
        (ManaColor::Black, 1),
        (ManaColor::Red, 1),
    ]);
    for pick in [giant, bird, cub] {
        let (player, options) = kit::card_choice(&mut e);
        assert_eq!(player, P0);
        assert!(options.contains(&pick), "{pick:?} of {options:?}");
        kit::choose(&mut e, &[pick]);
    }
    kit::settle(&mut e);
    assert_eq!(
        [bears, giant, thopter].map(|id| here(&e, id)),
        [false, true, true]
    );
    assert_eq!(
        [ring, bird, cub, angel].map(|id| here(&e, id)),
        [false, true, true, false]
    );
}

#[test]
fn black_alone_is_not_enough() {
    let (mut e, _, _) = cast(&[(ManaColor::White, 2), (ManaColor::Black, 2)]);
    kit::card_choice(&mut e);
    let own = kit::obj(&e, P0, index::HILL_GIANT);
    kit::choose(&mut e, &[own]);
    assert_eq!(kit::card_choice(&mut e).0, P1);
}
