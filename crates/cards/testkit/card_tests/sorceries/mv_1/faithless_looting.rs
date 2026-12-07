//! `cards/sorceries/mv_1/faithless_looting.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_engine::choice::ChoicePrompt;

fn faithless_looting() -> CardIndex {
    card_index("3d6fa57a-aa53-4b5c-b8af-a7612c823117")
}

/// Casts Faithless Looting at rules revision `revision` and stops at the
/// discard choice, returning its prompt and how many it asks for.
fn the_discard_question(revision: u16) -> (ChoicePrompt, u8, usize) {
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain()])
        .hand(0, &[faithless_looting(), island(), forest()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);
    let before = hand_count(&e, p0);
    cast_from_hand(&mut e, p0, faithless_looting());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        prompt,
        min,
        options,
        ..
    } = e.pending().clone()
    else {
        unreachable!("just waited for it")
    };
    // The Looting left the hand and two cards came: before - 1 + 2.
    assert_eq!(options.len(), before + 1, "the hand after the draw");
    (prompt, min, options.len())
}

fn hand_count(e: &Engine<RegistryLookup>, p: PlayerId) -> usize {
    e.state()
        .zones
        .list(baylee_engine::zone::ZoneLocation::Hand(p))
        .len()
}

/// Faithless Looting ({R} Sorcery): "Draw two cards, then discard two
/// cards. Flashback {2}{R}". The discard is asked of the caster's hand
/// after the draw, two cards exactly.
///
/// The question said "Choose 2 cards" and never what for (owner's QA,
/// BUGS.md #14, 07.12.2026): from rules revision 1 it is a discard
/// question, and below it the generic question every record and challenge
/// package was played with stays.
#[test]
fn faithless_looting_draws_two_then_asks_two_discards() {
    let (prompt, min, _) = the_discard_question(baylee_core::preset::RULES_REVISION);
    assert_eq!(min, 2);
    assert_eq!(prompt, ChoicePrompt::Discard);
    let (prompt, min, _) = the_discard_question(0);
    assert_eq!(min, 2);
    assert_eq!(prompt, ChoicePrompt::Generic);
}
