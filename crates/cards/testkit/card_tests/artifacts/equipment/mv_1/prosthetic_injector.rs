//! Prosthetic Injector: +0/+2 and toxic 1, which adds to the toxic a creature
//! has already.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8026533d-c0e7-48b7-9e1a-9a370899aa57")
}

#[test]
fn the_equipped_creature_poisons() {
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &[], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, card(), 2, &[bears], &[]);
    assert_eq!(pt(&e, bears), (2, 4));
    kit::attack(&mut e, &[bears]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    assert_eq!(e.state().players[1].poison, 1);
}

/// Two Injectors make toxic 2 (CR 702.164b).
#[test]
fn toxic_adds_up() {
    let own = [card(), card(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let injectors: Vec<ObjectId> = e
        .state()
        .battlefield_seen()
        .filter(|id| {
            let object = e.state().object(*id).unwrap();
            object.characteristics().types.contains(TypeSet::ARTIFACT)
        })
        .collect();
    assert_eq!(injectors.len(), 2);
    for source in injectors {
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 2,
            },
        )
        .unwrap();
        kit::aim(&mut e, &[bears], &[]);
        kit::settle(&mut e);
    }
    assert_eq!(pt(&e, bears), (2, 6));
    kit::attack(&mut e, &[bears]);
    kit::through_combat(&mut e);
    assert_eq!(e.state().players[1].poison, 2);
}
