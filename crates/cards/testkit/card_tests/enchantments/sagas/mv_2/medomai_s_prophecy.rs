//! `cards/enchantments/sagas/mv_2/medomai_s_prophecy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::ChoicePrompt;
use kit::{P0, P1};

fn prophecy() -> CardIndex {
    card_index("e2ea1901-68ac-4afc-adc2-ac6bc7465311")
}

/// Walks on, keeping every card looked at where it is, until `done` or one
/// of the questions this card asks.
fn walk(e: &mut Engine<RegistryLookup>, done: impl Fn(&Engine<RegistryLookup>) -> bool) {
    pass_until(e, |e| {
        done(e)
            || matches!(
                e.pending(),
                Pending::Arrange { .. }
                    | Pending::ChooseCardName { .. }
                    | Pending::ChooseCards {
                        prompt: ChoicePrompt::LookAtLibrary,
                        ..
                    }
            )
    });
}

/// The start of my next turn's upkeep.
fn my_upkeep(e: &Engine<RegistryLookup>) -> bool {
    e.state().turn.active == P0 && e.state().turn.step == baylee_engine::turn::Step::Upkeep
}

/// My next precombat main phase with the chapter resolved.
fn chapter_done(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
}

/// The Prophecy with chapters I and II behind it, naming Shock, at my upkeep
/// before chapter III.
fn before_chapter_three(hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut hand = hand.to_vec();
    hand.push(prophecy());
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[index::SHOCK, index::DEMYSTIFY]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, prophecy());
    walk(&mut e, |_| false);
    let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
        panic!("chapter I scries, got {:?}", e.pending());
    };
    assert_eq!((player, cards.len()), (P0, 2), "scry 2");
    e.apply(P0, look_answer(&cards, &[])).unwrap();
    walk(&mut e, |_| false);
    assert!(
        matches!(e.pending(), Pending::ChooseCardName { player: P0, .. }),
        "chapter II names a card, got {:?}",
        e.pending()
    );
    let card = index::SHOCK;
    e.apply(P0, PlayerAction::ChooseCardName { card, face: 0 })
        .unwrap();
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, my_upkeep);
    e
}

/// `seat` casts `card` at the opponent. Returns how many cards I drew.
fn cast(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> usize {
    let before = library_size(e, P0);
    if seat == P1 {
        kit::pass_once(e);
    }
    kit::float(e, seat, &[(ManaColor::Red, 1)]);
    kit::cast_at(e, seat, card, &[], &[P1]);
    before - library_size(e, P0)
}

#[test]
fn chapter_three_draws_two_for_the_first_spell_with_the_chosen_name() {
    let mut e = before_chapter_three(&[index::LIGHTNING_BOLT, index::SHOCK, index::SHOCK]);
    chapter_done(&mut e);
    assert_eq!(cast(&mut e, P0, index::LIGHTNING_BOLT), 0, "another name");
    assert_eq!(cast(&mut e, P1, index::SHOCK), 0, "not my spell");
    assert_eq!(cast(&mut e, P0, index::SHOCK), 2);
    assert_eq!(cast(&mut e, P0, index::SHOCK), 0, "the second one");
}

/// The chosen name outlives the Saga: the delayed trigger was made with it
/// (CR 603.7), and a chapter III whose Saga is already gone reads the name it
/// last had (CR 113.7a).
#[test]
fn the_first_named_spell_draws_two_after_the_saga_was_destroyed() {
    for in_response in [false, true] {
        let mut e = before_chapter_three(&[index::LIGHTNING_BOLT, index::SHOCK]);
        let saga = kit::obj(&e, P0, prophecy());
        if in_response {
            pass_until(&mut e, |e| {
                e.state().turn.phase == Phase::FirstMain && !stack_is_empty(e)
            });
        } else {
            chapter_done(&mut e);
        }
        kit::pass_once(&mut e);
        kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
        kit::cast_at(&mut e, P1, index::DEMYSTIFY, &[saga], &[]);
        chapter_done(&mut e);
        assert_eq!(kit::zone_of(&e, saga), Zone::Graveyard);
        assert_eq!(cast(&mut e, P0, index::LIGHTNING_BOLT), 0, "another name");
        assert_eq!(cast(&mut e, P0, index::SHOCK), 2, "{in_response}");
    }
}

#[test]
fn a_named_spell_cast_before_chapter_three_was_the_first_and_the_offer_ends_with_the_turn() {
    let mut e = before_chapter_three(&[index::SHOCK, index::SHOCK]);
    assert_eq!(cast(&mut e, P0, index::SHOCK), 0, "nothing listens yet");
    chapter_done(&mut e);
    assert_eq!(cast(&mut e, P0, index::SHOCK), 0, "not the first this turn");

    let mut e = before_chapter_three(&[index::SHOCK]);
    chapter_done(&mut e);
    reach_their_main_phase(&mut e, P1);
    kit::pass_once(&mut e);
    assert_eq!(cast(&mut e, P0, index::SHOCK), 0, "this turn only");
}

#[test]
fn chapter_four_shows_the_top_card_of_each_library_and_the_saga_is_gone() {
    let mut e = before_chapter_three(&[]);
    let saga = kit::obj(&e, P0, prophecy());
    chapter_done(&mut e);
    reach_their_main_phase(&mut e, P1);
    let mut seen = vec![];
    for _ in 0..2 {
        walk(&mut e, |_| false);
        let Pending::ChooseCards {
            player: P0,
            options,
            prompt: ChoicePrompt::LookAtLibrary,
            ..
        } = e.pending().clone()
        else {
            panic!("a look at one card, got {:?}", e.pending());
        };
        assert_eq!(options.len(), 1);
        seen.push(e.state().object(options[0]).unwrap().owner);
        assert_eq!(kit::zone_of(&e, options[0]), Zone::Library);
        let objects = vec![];
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
    }
    seen.sort_unstable();
    assert_eq!(seen, [P0, P1], "each player's library");
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        kit::zone_of(&e, saga),
        Zone::Graveyard,
        "sacrificed after IV"
    );
}
