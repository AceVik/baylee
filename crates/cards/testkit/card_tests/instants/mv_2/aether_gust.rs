//! Aether Gust: a red or green spell or permanent goes to the end of its
//! owner's library that the owner picks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ecf1e378-d6bc-4ee0-800e-eb8a955d781f")
}

/// Aims the Gust at `target`, one of exactly `offered`, and lets it resolve up
/// to the owner's question, which `owner` answers with `top`.
#[track_caller]
fn gust(
    e: &mut Engine<RegistryLookup>,
    offered: &[ObjectId],
    target: ObjectId,
    owner: PlayerId,
    top: bool,
) {
    cast_with_floating(e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected: {:?}", e.pending());
    };
    assert_eq!(options.len(), offered.len(), "{options:?}");
    assert!(offered.iter().all(|o| options.contains(o)), "{options:?}");
    kit::aim(e, &[target], &[]);
    assert_eq!(kit::until_asked(e), owner, "its owner chooses");
    kit::yes_no(e, top);
    kit::settle(e);
}

/// A red spell leaves the stack without being countered or resolving, and its
/// owner takes the top.
#[test]
fn a_red_spell_goes_on_top_of_its_owners_library() {
    let (giant, lions, shock) = (index::HILL_GIANT, index::SAVANNAH_LIONS, index::SHOCK);
    let mut e = kit::game_now(SEED, &[giant], &[lions], &[card()], &[shock]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::pass_once(&mut e);
    cast_with_floating(&mut e, P1, shock);
    kit::aim(&mut e, &[], &[P0]);
    let spell = on_stack(&e, shock).expect("the Shock was cast");
    kit::pass_once(&mut e);
    let mine = kit::obj(&e, P0, giant);
    gust(&mut e, &[spell, mine], spell, P1, true);
    assert_eq!(kit::top_of(&e, P1, 1), [spell]);
    assert_eq!(kit::life(&e, P0), 20, "the Shock never resolved");
}

/// A permanent goes too, whoever controls it, and the bottom is as good an
/// answer.
#[test]
fn a_green_permanent_goes_to_the_bottom_when_its_owner_says_so() {
    let (bears, lions) = (index::GRIZZLY_BEARS, index::SAVANNAH_LIONS);
    let mut e = kit::game_now(SEED, &[lions], &[bears, lions], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    let theirs = kit::obj(&e, P1, bears);
    gust(&mut e, &[theirs], theirs, P1, false);
    let library = e.state().zones.list(ZoneLocation::Library(P1));
    assert_eq!(library.first(), Some(&theirs));
}
