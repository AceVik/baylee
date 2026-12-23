//! Twist Allegiance — {6}{R} — Sorcery
//! Both armies change sides for a turn, rested and in a hurry.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5b33f3f0-80d3-4ea2-b73b-74510c9f6071")
}

/// "You and target opponent each gain control of all creatures the other controls
/// until end of turn. Untap those creatures. Those creatures gain haste until end
/// of turn." The Bears attacked before; they go over untapped and do not come
/// straight back.
#[test]
fn the_armies_swap_untapped_and_hasty() {
    let (bears, giant, elf) = (
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::LLANOWAR_ELVES,
    );
    let mut e = kit::game_now(SEED, &[bears], &[giant, elf], &[card()], &[]);
    let bears = kit::obj(&e, P0, bears);
    let theirs = [giant, elf].map(|c| kit::obj(&e, P1, c));
    kit::attack(&mut e, &[bears]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert!(kit::tapped(&e, bears));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 6)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    let controller = |e: &Engine<RegistryLookup>, id| e.state().object(id).unwrap().controller;
    assert_eq!(controller(&e, bears), P1);
    assert!(!kit::tapped(&e, bears));
    for id in theirs {
        assert_eq!(controller(&e, id), P0);
    }
    for id in [bears, theirs[0], theirs[1]] {
        let now = e.state().object(id).unwrap().characteristics();
        assert!(now.keywords.contains(KeywordSet::HASTE));
    }
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(controller(&e, bears), P0);
    for id in theirs {
        assert_eq!(controller(&e, id), P1);
    }
}
