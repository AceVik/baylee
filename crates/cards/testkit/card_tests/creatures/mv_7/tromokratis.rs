//! Tromokratis: hexproof outside combat, and blocked by every creature the
//! defending player controls or by none.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9aa2f27b-4c00-44c1-8bc4-014350f05b6d")
}

fn hexproof(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let object = e.state().object(id).expect("object exists");
    let keywords = object.characteristics().keywords;
    keywords.contains(KeywordSet::HEXPROOF)
}

fn blocks(e: &mut Engine<RegistryLookup>, blockers: &[(ObjectId, ObjectId)]) -> bool {
    let blockers = blockers.to_vec();
    e.apply(P1, PlayerAction::DeclareBlockers { blockers })
        .is_ok()
}

/// One blocker of two is too few; both together are enough.
#[test]
fn all_of_them_block_it() {
    let theirs = [index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &[], &[]);
    let kraken = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    assert!(hexproof(&e, kraken));
    kit::attack(&mut e, &[kraken]);
    assert!(!hexproof(&e, kraken), "it is attacking");
    assert!(!blocks(&mut e, &[(bears, kraken)]));
    assert!(blocks(&mut e, &[(bears, kraken), (giant, kraken)]));
    kit::through_combat(&mut e);
    assert!(hexproof(&e, kraken), "combat is over");
}

/// A creature that is tapped can't block, so none of the others may.
#[test]
fn a_tapped_creature_keeps_the_others_from_blocking() {
    let theirs = [index::GRIZZLY_BEARS, index::HILL_GIANT];
    let own = [card(), index::ICY_MANIPULATOR];
    let mut e = kit::game_now(SEED, &own, &theirs, &[], &[]);
    let kraken = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, index::ICY_MANIPULATOR, 0, &[giant], &[]);
    assert!(kit::tapped(&e, giant));
    let able = kit::attackers_offered(&mut e);
    assert_eq!(able, vec![kraken]);
    let attackers = vec![(kraken, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    for _ in 0..6 {
        match e.pending().clone() {
            Pending::ChooseBlockers { .. } => {
                assert!(!blocks(&mut e, &[(bears, kraken)]));
                assert!(blocks(&mut e, &[]));
            }
            _ if e.state().turn.phase == Phase::SecondMain => break,
            _ => kit::pass_once(&mut e),
        }
    }
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 12);
}
