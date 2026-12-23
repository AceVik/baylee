//! Crystallization: the enchanted creature is held, and shatters when
//! something targets it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3e50d4c9-343b-42e7-b777-9d479e97e776")
}

/// "Enchanted creature can't attack or block. When enchanted creature becomes
/// the target of a spell or ability, exile that creature."
#[test]
fn the_held_creature_is_exiled_when_a_spell_targets_it() {
    let (bears, ogre, growth) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::GIANT_GROWTH);
    let mut e = kit::game_now(SEED, &[bears, ogre], &[], &[card(), growth, growth], &[]);
    let (held, free) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, card(), &[held], &[]);
    assert_eq!(
        kit::zone_of(&e, held),
        Zone::Battlefield,
        "its own casting is no such target"
    );
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, growth, &[free], &[]);
    assert_eq!(kit::zone_of(&e, held), Zone::Battlefield);
    assert_eq!(kit::attackers_offered(&mut e), [free]);
    e.apply(P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    kit::through_combat(&mut e);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, growth, &[held], &[]);
    assert_eq!(kit::zone_of(&e, held), Zone::Exile);
    assert!(
        in_graveyard(&e, P0, card()).is_some(),
        "the Aura has nothing left"
    );
}
