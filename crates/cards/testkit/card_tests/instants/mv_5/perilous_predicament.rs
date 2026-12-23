//! Perilous Predicament, played against two opponents: all of them choose, then all of it
//! is sacrificed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{P2, table};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("169728d6-7820-4a6d-a815-70714ad3e887")
}

fn here(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    kit::zone_of(e, id) == Zone::Battlefield
}

#[test]
fn each_opponent_sacrifices_one_of_each_and_the_caster_nothing() {
    let mut e = table(
        SEED,
        &[
            (&[index::ORNITHOPTER, gray_ogre()], &[card()]),
            (
                &[index::ORNITHOPTER, index::GRIZZLY_BEARS, index::HILL_GIANT],
                &[],
            ),
            (&[index::GRIZZLY_BEARS, serra_angel()], &[]),
        ],
    );
    let thopter = kit::obj(&e, P1, index::ORNITHOPTER);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let cub = kit::obj(&e, P2, index::GRIZZLY_BEARS);
    let angel = kit::obj(&e, P2, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, P0, card());
    // The only artifact creature of player 1 is no question.
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P1);
    assert_eq!(options.len(), 2, "{options:?}");
    assert!(options.contains(&bears) && options.contains(&giant));
    kit::choose(&mut e, &[bears]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(
        player, P2,
        "without an artifact creature the other one still goes"
    );
    assert_eq!(options.len(), 2);
    assert!(
        here(&e, bears) && here(&e, thopter),
        "nothing goes in between"
    );
    kit::choose(&mut e, &[angel]);
    kit::settle(&mut e);
    assert_eq!(
        [thopter, bears, giant, cub, angel].map(|id| here(&e, id)),
        [false, false, true, true, false]
    );
    assert!(here(&e, kit::obj(&e, P0, index::ORNITHOPTER)));
    assert!(here(&e, kit::obj(&e, P0, gray_ogre())));
}

#[test]
fn a_creature_that_cannot_die_is_sacrificed_all_the_same() {
    let mut e = kit::game_now(SEED, &[], &[index::DARKSTEEL_MYR], &[card()], &[]);
    let myr = kit::obj(&e, P1, index::DARKSTEEL_MYR);
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(
        kit::zone_of(&e, myr),
        Zone::Graveyard,
        "indestructible is about destroying"
    );
}
