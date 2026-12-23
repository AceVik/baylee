//! Conjurer's Mantle: a card of the attacker's kind among the top six, and no
//! other.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("21b520c6-c94a-475a-a824-dd96394ea55b")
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

/// "You may reveal a card that shares a creature type with that creature": a
/// Goblin finds the other Goblin and is not offered the Giant beside it.
#[test]
fn a_goblin_wearing_it_finds_a_goblin() {
    let goblins = index::MONS_S_GOBLIN_RAIDERS;
    let mut e = kit::game_now(SEED, &[card(), goblins], &[], &[], &[]);
    let kin = kit::put_on_top(&mut e, P0, index::GOBLIN_BALLOON_BRIGADE);
    let giant = kit::put_on_top(&mut e, P0, index::HILL_GIANT);
    let wearer = kit::obj(&e, P0, goblins);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, card(), 0, &[wearer], &[]);
    assert_eq!(pt(&e, wearer), (2, 2));
    swing(&mut e, &[wearer]);
    assert!(!kit::tapped(&e, wearer), "vigilance");
    let (chooser, offered) = kit::card_choice(&mut e);
    assert_eq!((chooser, offered), (P0, vec![kin]));
    kit::choose(&mut e, &[kin]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, kin), Zone::Hand);
    assert_eq!(kit::zone_of(&e, giant), Zone::Library);
}
