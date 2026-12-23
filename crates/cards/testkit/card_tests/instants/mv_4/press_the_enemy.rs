//! Press the Enemy: bounces a spell or permanent and answers with one no
//! bigger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("347a3622-4425-4ba4-821d-ef3d00beb058")
}

/// "Return target spell or nonland permanent an opponent controls to its
/// owner's hand. You may cast an instant or sorcery spell with equal or lesser
/// mana value from your hand without paying its mana cost."
#[test]
fn it_returns_a_permanent_and_casts_a_spell_no_bigger() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let hand = [card(), bolt, index::MURDER, index::MEMNITE];
    let theirs = [bears, index::FOREST];
    let mut e = kit::game_now(SEED, &[bears], &theirs, &hand, &[]);
    let (target, land) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, index::FOREST));
    let (mine, answer) = (kit::obj(&e, P0, bears), in_hand(&e, P0, bolt).unwrap());
    let before = kit::life(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(options.as_slice(), [target], "not {land:?}, not {mine:?}");
    kit::aim(&mut e, &[target], &[]);
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!(in_hand(&e, P1, bears), Some(target));
    assert_eq!((player, offer), (P0, vec![answer]), "mana value 2 or less");
    kit::choose(&mut e, &[answer]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), before - 3);
}

/// A spell goes back unresolved, and the free spell may be declined.
#[test]
fn it_returns_a_spell() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[bears], &[card(), bolt]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, bears);
    let spell = on_stack(&e, bears).unwrap();
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P1, card());
    kit::aim(&mut e, &[spell], &[]);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P0, bears), Some(spell));
    assert!(in_hand(&e, P1, bolt).is_some());
}
