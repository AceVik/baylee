//! Mantle of the Ancients: Auras and Equipment of the graveyard onto the
//! creature it enchants, which counts them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7424560f-557f-4bc9-a3e7-eb890c73aaa3")
}

/// "When this Aura enters, return any number of target Aura and/or Equipment
/// cards from your graveyard to the battlefield attached to enchanted creature.
/// Enchanted creature gets +1/+1 for each Aura and Equipment attached to it."
#[test]
fn everything_buried_comes_back_onto_the_creature() {
    let (bears, holy, sword) = (
        index::GRIZZLY_BEARS,
        index::HOLY_STRENGTH,
        index::BONESPLITTER,
    );
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[card(), holy, sword, bears], &[]);
    let (host, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    let gone = [
        kit::into_graveyard(&mut e, P0, holy),
        kit::into_graveyard(&mut e, P0, sword),
    ];
    let body = kit::into_graveyard(&mut e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, card());
    let offered = pass_until_targets(&mut e, P0);
    assert!(
        offered.contains(&host) && !offered.contains(&theirs),
        "a creature you control"
    );
    kit::aim(&mut e, &[host], &[]);
    let offered = pass_until_targets(&mut e, P0);
    assert!(!offered.contains(&body));
    kit::aim(&mut e, &gone, &[]);
    kit::settle(&mut e);
    for card in gone {
        assert_eq!(e.state().object(card).unwrap().attached_to, Some(host));
    }
    // Holy Strength +1/+2, Bonesplitter +2/+0, and three attachments.
    assert_eq!(pt(&e, host), (2 + 1 + 2 + 3, 2 + 2 + 3));
}
