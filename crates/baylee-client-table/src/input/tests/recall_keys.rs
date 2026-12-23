//! The keys of an answer where the memory and the runs are: what `Y`, `N`,
//! `Enter` and `⇧Enter` send, and when they send nothing.

use super::cancel_cast::after_pressing_all;
use crate::Duel;
use crate::recall::tests::{THEM, THIRD, Table, at, may, question};
use baylee_engine::choice::{Pending, PlayerAction, YesNoPrompt};
use bevy::prelude::KeyCode;

/// The table after these keys, with what they sent.
fn press(table: Table, keys: &[KeyCode], asked: Pending) -> (Table, Vec<PlayerAction>) {
    let mut duel: Duel = after_pressing_all(table.into_duel(), keys);
    let sent = duel.take_outbox();
    (Table::of(duel, asked), sent)
}

/// `⇧Enter` on a run aimed at two players sends each trigger where it was
/// aimed, not all of them at the first.
#[test]
fn shift_enter_sends_every_pick_of_a_run_as_it_was_made() {
    let mut table = Table::new();
    table.waiting(3);
    table.ask();
    table.click(THEM);
    table.click(THIRD);
    let (mut table, sent) = press(table, &[KeyCode::ShiftLeft, KeyCode::Enter], question());
    assert_eq!(sent, [at(THEM)]);
    table.waiting(2);
    table.duel().receive_choice(question());
    assert_eq!(table.wait(0.0), [at(THIRD)]);
    table.waiting(1);
    table.duel().receive_choice(question());
    assert_eq!(table.wait(5.0), [], "the third has no target yet");
}

/// The second half of a double press lands on the next question: it answers
/// nothing there, and the press after it does.
#[test]
fn a_key_on_a_question_that_has_only_just_come_sends_nothing() {
    let mays = may(YesNoPrompt::MayDo);
    for (key, yes) in [(KeyCode::KeyY, true), (KeyCode::KeyN, false)] {
        let mut table = Table::of(Table::new().into_duel(), mays.clone());
        table.receive();
        let (mut table, sent) = press(table, &[key], mays.clone());
        assert_eq!(sent, []);
        assert_eq!(table.wait(0.4), []);
        let (_, sent) = press(table, &[key], mays.clone());
        assert_eq!(sent, [PlayerAction::YesNo(yes)]);
    }

    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut table = Table::new();
        table.receive();
        table.click(THEM);
        let (mut table, sent) = press(table, &[key], question());
        assert_eq!(sent, []);
        assert_eq!(table.wait(0.4), []);
        let (_, sent) = press(table, &[key], question());
        assert_eq!(sent, [at(THEM)]);
    }
}

/// `N` while the memory is about to say yes: the yes does not go out, also
/// where the key came too soon to be the answer.
#[test]
fn a_no_during_the_beat_beats_a_remembered_yes() {
    let mays = may(YesNoPrompt::MayDo);
    let mut table = Table::of(Table::new().into_duel(), mays.clone());
    table.ask();
    table.remember(2);
    table.duel().submit(PlayerAction::YesNo(true));
    table.duel().take_outbox();
    table.wait(0.0);

    table.receive();
    assert!(table.duel().recall.is_answering());
    assert_eq!(table.wait(0.4), []);
    let (table, sent) = press(table, &[KeyCode::KeyN], mays.clone());
    assert_eq!(sent, [PlayerAction::YesNo(false)]);

    let mut table = table;
    table.wait(0.0);
    table.receive();
    let (mut table, sent) = press(table, &[KeyCode::KeyN], mays);
    assert_eq!(sent, []);
    assert_eq!(table.wait(5.0), [], "the question is the player's");
    assert!(table.duel().interaction.as_ref().unwrap().is_mine());
}
