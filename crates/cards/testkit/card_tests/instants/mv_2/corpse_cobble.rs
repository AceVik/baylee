//! Corpse Cobble, played from the hand and from the graveyard: the parts add up.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("5b0b6c8f-472a-4ee2-8368-3b17a2df498d")
}

fn cobble(e: &mut Engine<RegistryLookup>, parts: &[ObjectId]) -> ObjectId {
    let before = tokens_of(e, P0);
    for _ in 0..12 {
        match e.pending().clone() {
            Pending::ChooseNumber { player, .. } => {
                let n = u32::try_from(parts.len()).unwrap();
                e.apply(player, PlayerAction::ChooseNumber(n)).unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                let objects = options.into_iter().filter(|o| parts.contains(o)).collect();
                e.apply(player, PlayerAction::ChooseObjects { objects })
                    .unwrap();
            }
            _ => break,
        }
    }
    kit::settle(e);
    let made: Vec<ObjectId> = tokens_of(e, P0)
        .into_iter()
        .filter(|t| !before.contains(t))
        .collect();
    assert_eq!(made.len(), 1, "one Zombie each time");
    made[0]
}

#[test]
fn the_zombie_is_as_big_as_its_parts() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), serra_angel(), ornithopter()],
        &[],
        &[card()],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P0, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    let zombie = cobble(&mut e, &[ogre, angel]);
    assert_eq!(pt(&e, zombie), (6, 6));
    assert!(keywords(&e, zombie).contains(baylee_cards_dsl::KeywordSet::MENACE));
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
}

#[test]
fn flashback_asks_for_the_parts_again() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let spell = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 4)]);
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, baylee_engine::choice::CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    let zombie = cobble(&mut e, &[ogre]);
    assert_eq!(pt(&e, zombie), (2, 2));
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
}
