//! Cass, Hand of Vengeance: what the dead creature wore goes to another one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f9b6b1db-37c6-43d4-b762-6c9770da5964")
}

/// "Whenever Cass or another creature you control dies, if it was enchanted or
/// equipped, return any number of Aura cards that were attached to it from your
/// graveyard to the battlefield attached to target creature, then attach any
/// number of Equipment that were attached to it to that creature."
#[test]
fn auras_and_equipment_of_the_dead_go_to_the_target() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let (holy, splitter) = (index::HOLY_STRENGTH, index::BONESPLITTER);
    let mut e = kit::game_now(
        SEED,
        &[card(), bears, ogre, splitter],
        &[],
        &[holy, holy],
        &[],
    );
    let (dying, heir) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    let sword = kit::obj(&e, P0, splitter);
    let other = kit::into_graveyard(&mut e, P0, holy);
    let worn = in_hand(&e, P0, holy).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, holy, &[dying], &[]);
    kit::use_ability(&mut e, P0, splitter, 1, &[dying], &[]);
    assert_eq!(e.state().object(sword).unwrap().attached_to, Some(dying));
    bury(&mut e, &[dying]);
    kit::pass_once(&mut e);
    assert!(pass_until_targets(&mut e, P0).contains(&heir));
    kit::aim(&mut e, &[heir], &[]);
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered, [worn], "the other one was never attached to it");
    assert_eq!(kit::zone_of(&e, other), Zone::Graveyard);
    kit::choose(&mut e, &[worn]);
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered, [sword]);
    kit::choose(&mut e, &[sword]);
    kit::settle(&mut e);
    for card in [worn, sword] {
        assert_eq!(e.state().object(card).unwrap().attached_to, Some(heir));
    }
}

/// "If it was enchanted or equipped": a bare creature asks nothing.
#[test]
fn a_bare_creature_leaves_nothing() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[], &[]);
    let dying = kit::obj(&e, P0, bears);
    kill(&mut e, dying);
    assert!(stack_is_empty(&e));
}
