//! Brass Knuckles — {4} — Artifact — Equipment
//! They come in pairs, and only a pair hits twice.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5a8630a8-804e-4789-b9a3-96d9ede5e188")
}

/// "When you cast this spell, copy it. Equipped creature has double strike as
/// long as two or more Equipment are attached to it."
#[test]
fn one_spell_is_a_pair_and_the_pair_gives_double_strike() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let wearer = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let pair: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| *id != wearer && e.state().object(*id).unwrap().controller == P0)
        .collect();
    assert_eq!(pair.len(), 2);
    let tokens = pair
        .iter()
        .filter(|id| !e.state().object(**id).unwrap().is_card());
    assert_eq!(tokens.count(), 1, "the copy became a token");
    for (worn, twice) in pair.into_iter().zip([false, true]) {
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source: worn,
                ability_index: 2,
            },
        )
        .unwrap();
        kit::aim(&mut e, &[wearer], &[]);
        kit::settle(&mut e);
        assert_eq!(e.state().object(worn).unwrap().attached_to, Some(wearer));
        let strikes = keywords(&e, wearer).contains(KeywordSet::DOUBLE_STRIKE);
        assert_eq!(strikes, twice);
    }
}

/// "Two or more Equipment": any second one will do.
#[test]
fn another_equipment_makes_the_pair() {
    let (bears, splitter) = (index::GRIZZLY_BEARS, index::BONESPLITTER);
    let board = [card(), splitter, bears];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let wearer = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    kit::use_ability(&mut e, P0, card(), 2, &[wearer], &[]);
    assert!(!keywords(&e, wearer).contains(KeywordSet::DOUBLE_STRIKE));
    kit::use_ability(&mut e, P0, splitter, 0, &[wearer], &[]);
    assert!(keywords(&e, wearer).contains(KeywordSet::DOUBLE_STRIKE));
}
