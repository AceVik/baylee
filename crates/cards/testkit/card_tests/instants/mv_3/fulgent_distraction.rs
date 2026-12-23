//! Fulgent Distraction: two creatures are tapped and both lose their
//! Equipment.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7996904a-1d7c-4d95-8fd8-431272c7c7e0")
}

/// "Choose two target creatures. Tap those creatures, then unattach all
/// Equipment from them."
#[test]
fn both_creatures_are_tapped_and_lose_their_equipment() {
    let (bears, ogre, axe) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::BONESPLITTER);
    let mut e = kit::game_now(SEED, &[bears, ogre, axe, axe], &[], &[card()], &[]);
    let two = [kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre)];
    let axes = all_on_battlefield(&e, P0, axe);
    for (equipment, bearer) in axes.iter().zip(two) {
        kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
        let offer = priority_offer(&e);
        let equip = offer
            .abilities
            .iter()
            .find(|(id, _)| id == equipment)
            .expect("equip");
        let equip = PlayerAction::ActivateAbility {
            source: *equipment,
            ability_index: equip.1,
        };
        e.apply(P0, equip).unwrap();
        kit::aim(&mut e, &[bearer], &[]);
        kit::settle(&mut e);
        assert_eq!(pt(&e, bearer), (4, 2));
    }
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &two[..1], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("two target creatures: {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &two[1..], "two different creatures");
    kit::aim(&mut e, &two[1..], &[]);
    kit::settle(&mut e);
    for creature in two {
        assert_eq!(
            (pt(&e, creature), kit::tapped(&e, creature)),
            ((2, 2), true)
        );
    }
    assert!(
        axes.iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Battlefield)
    );
}
