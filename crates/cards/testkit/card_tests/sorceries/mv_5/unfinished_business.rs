//! Unfinished Business: a creature comes back, and what was attached to such
//! creatures comes back attached to it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("800cfd70-6a97-40eb-8dc0-40b762e4db76")
}

/// A graveyard with a creature, an Aura and an Equipment, and the spell on the
/// stack aimed at all three.
#[track_caller]
fn aimed(theirs: &[CardIndex]) -> (Engine<RegistryLookup>, [ObjectId; 3]) {
    let cards = [
        index::GRIZZLY_BEARS,
        index::HOLY_STRENGTH,
        index::BONESPLITTER,
    ];
    let hand = [card(), cards[0], cards[1], cards[2], index::SHOCK];
    let mut e = kit::game_now(SEED, &[], &[], &hand, theirs);
    let ids = cards.map(|c| kit::into_graveyard(&mut e, P0, c));
    kit::into_graveyard(&mut e, P0, index::SHOCK);
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[ids[0]], &[]);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending()
    else {
        panic!("the second targets were expected, got {:?}", e.pending())
    };
    assert_eq!((*min, *max), (0, 2), "up to two");
    let mut offered = options.clone();
    offered.sort_unstable();
    let mut both = vec![ids[1], ids[2]];
    both.sort_unstable();
    assert_eq!(offered, both, "Aura and Equipment cards of your graveyard");
    kit::aim(&mut e, &[ids[1], ids[2]], &[]);
    (e, ids)
}

/// "Return target creature card from your graveyard to the battlefield, then
/// return up to two target Aura and/or Equipment cards from your graveyard to
/// the battlefield attached to that creature."
#[test]
fn the_aura_and_the_equipment_come_back_on_the_creature() {
    let (mut e, [bears, aura, axe]) = aimed(&[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    for id in [aura, axe] {
        assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
        assert_eq!(e.state().object(id).unwrap().attached_to, Some(bears));
    }
    assert_eq!(pt(&e, bears), (5, 4), "+1/+2 and +2/+0");
}

/// With the creature card gone the other targets are still legal: the
/// Equipment comes back alone, and the Aura has nothing to enchant.
#[test]
fn without_the_creature_the_equipment_comes_alone_and_the_aura_stays() {
    let (mut e, [bears, aura, axe]) = aimed(&[index::CREMATE]);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P1, index::CREMATE);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
    assert_eq!(kit::zone_of(&e, axe), Zone::Battlefield);
    assert_eq!(e.state().object(axe).unwrap().attached_to, None);
    assert_eq!(kit::zone_of(&e, aura), Zone::Graveyard);
}
