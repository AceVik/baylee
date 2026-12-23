//! Lim-Dûl's Vault at the house's chair, on a real table: it sees the five
//! cards while it decides about the life, and stops paying in time.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_core::preset::RULES_REVISION;
use baylee_engine::choice::{Pending, PlayerAction, YesNoPrompt};
use baylee_gamehost::Session;
use common::{ME, THEM, first_main, preset};

/// Resolves a Vault cast with this board in play: the offers that were made,
/// each with whether a land was among the five cards, and the life left.
fn dug(board: &[&str], seed: u64) -> (Vec<(bool, bool)>, i32) {
    let mut preset = preset((&["Lim-Dûl's Vault"], board), (&[], &[]), seed);
    preset.house_rules.rules_revision = RULES_REVISION;
    let mut session = Session::new(&preset).expect("a table");
    session.take_over(ME);
    session.take_over(THEM);
    let (legal, _) = first_main(&mut session);
    for source in legal.mana_abilities {
        session
            .act(ME, PlayerAction::ActivateManaAbility { source })
            .expect("a land taps for mana");
    }
    let Pending::Priority { legal, .. } = session.pending().clone() else {
        panic!("priority after the mana")
    };
    let vault = *legal.castable.first().expect("the Vault can be cast");
    session
        .act(ME, PlayerAction::CastSpell { card: vault })
        .expect("cast");
    let mut offers = Vec::new();
    for _ in 0..256 {
        let asked = session.pending().asked().expect("someone is asked");
        let (pending, view) = session.view_for_with_context(asked).expect("a view");
        let life = view.seat(ME).expect("the seat").life;
        if matches!(pending, Pending::Priority { .. }) && view.stack.is_empty() {
            return (offers, life);
        }
        if let Pending::YesNo {
            prompt: YesNoPrompt::PayLife { amount: 1, .. },
            ..
        } = pending
        {
            assert_eq!((asked, view.looking_at.len()), (ME, 5), "the five in view");
            let other = session.view_for_with_context(THEM);
            assert!(other.is_none_or(|(_, view)| view.looking_at.is_empty()));
            let land = view
                .looking_at
                .iter()
                .any(|card| card.types.contains(baylee_core::types::TypeSet::LAND));
            // The chair itself answers, which is told what the life is for.
            assert!(session.release(ME));
            session.pump_at_most(1);
            session.take_over(ME);
            let left = session.state().players[0].life;
            offers.push((land, left < life));
            continue;
        }
        let action = if matches!(pending, Pending::Priority { .. }) {
            PlayerAction::PassPriority
        } else {
            session
                .house_action(asked)
                .expect("the house has an answer")
        };
        session.act(asked, action).expect("an offered answer");
    }
    panic!("the Vault never finished: {offers:?}");
}

/// Two lands in play: a land on top is what the house is looking for.
#[test]
fn the_house_stops_at_a_card_it_needs() {
    for seed in 1..=4 {
        let (offers, life) = dug(&["Island", "Swamp"], seed);
        let (last, before) = offers.split_last().expect("an offer was made");
        assert!(!last.1, "it ends with a no");
        assert!(
            before.iter().all(|(land, paid)| *paid && !land),
            "{offers:?}"
        );
        let paid = i32::try_from(before.len()).unwrap();
        assert!(life >= 10, "life to live on");
        assert_eq!(life, start_life() - paid, "one life for each look");
    }
}

/// The preset's starting life.
fn start_life() -> i32 {
    let mut session = Session::new(&preset((&[], &["Island"]), (&[], &[]), 1)).expect("a table");
    session.take_over(ME);
    session.take_over(THEM);
    let (_, view) = first_main(&mut session);
    view.seat(ME).expect("the seat").life
}
