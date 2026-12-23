//! Moonsilver Spear: the equipped creature strikes first and brings an Angel
//! each time it attacks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d99bcf62-db93-40db-8844-3d0af0756a0c")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// "Equipped creature has first strike. Whenever equipped creature attacks,
/// create a 4/4 white Angel creature token with flying. Equip {4}"
#[test]
fn an_angel_comes_as_the_equipped_creature_attacks() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[card(), bears, ogre], &[], &[], &[]);
    let (bearer, other) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    kit::use_ability(&mut e, P0, card(), 2, &[bearer], &[]);
    assert!(keywords(&e, bearer).contains(KeywordSet::FIRST_STRIKE));
    assert!(!keywords(&e, other).contains(KeywordSet::FIRST_STRIKE));
    swing(&mut e, &[bearer, other]);
    kit::settle(&mut e);
    let angels = tokens_of(&e, P0);
    assert_eq!(angels.len(), 1, "the bearer attacks, not the other");
    assert_eq!(pt(&e, angels[0]), (4, 4));
    assert!(keywords(&e, angels[0]).contains(KeywordSet::FLYING));
}
