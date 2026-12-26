//! The answers to a trigger's target, a run of equal ones and a remembered
//! one, as the shelf says them (`crate::recall`).
use super::*;
use crate::cardtext::CardTexts;
use crate::recall::tests::{ME, THEM, THIRD, Table};
use baylee_client_core::interaction::Pick;

/// The row's actions and words, in English.
fn row(table: &mut Table) -> Vec<(PromptAction, String)> {
    let (kept, texts) = (table.kept(), CardTexts::default());
    let duel = table.duel();
    answers_in(
        &duel,
        Lang::En,
        (false, false, false),
        Some((&texts, &kept)),
    )
    .into_iter()
    .filter_map(|(says, words)| match says {
        Says::Answer(action) => Some((action, words)),
        Says::Command(_) => None,
    })
    .collect()
}

fn says(row: &[(PromptAction, String)]) -> Vec<&str> {
    row.iter().map(|(_, words)| words.as_str()).collect()
}

/// Nothing is aimed: there is no confirm, because an empty one would be a
/// silent no. "Don't" is the no.
#[test]
fn one_trigger_offers_dont_and_remember() {
    let mut table = Table::new();
    table.ask();
    let row = row(&mut table);
    assert_eq!(says(&row), ["Don't", "Remember"]);
    assert_eq!(row[0].0, PromptAction::No);
}

#[test]
fn a_target_on_the_own_side_brings_the_confirm() {
    let mut table = Table::new();
    table.ask();
    table.click(ME);
    let row = row(&mut table);
    assert_eq!(row[0].0, PromptAction::Confirm);
    assert_eq!(says(&row)[1..], ["Don't", "Remember"]);
}

/// The words say what goes out, at each step of a run of four.
#[test]
fn a_run_says_what_the_confirm_sends() {
    let mut table = Table::new();
    table.waiting(4);
    table.ask();
    assert_eq!(says(&row(&mut table)), ["None of the 4", "Remember"]);
    table.click(THEM);
    let target = baylee_client_core::recall::words::given(
        baylee_client_core::recall::verdict::Given::Target(Pick::Seat(THEM)),
        true,
        Lang::En,
        &crate::recall::TableNames {
            duel: &table.duel(),
            lang: Lang::En,
            texts: None,
        },
    );
    assert_eq!(
        says(&row(&mut table)),
        [
            format!("All 4 at {target}").as_str(),
            "Not for the other 3",
            "Remember"
        ]
    );
    // Two targets are no one answer, so there is nothing to remember.
    table.click(THIRD);
    assert_eq!(
        says(&row(&mut table)),
        ["Send 2 of 4", "Not for the other 2"]
    );
    table.click(THIRD);
    table.click(THIRD);
    assert_eq!(says(&row(&mut table)), ["Send all 4"]);
}

/// While a remembered answer waits its moment, the shelf says which, and the
/// one answer to it is to stop it.
#[test]
fn a_remembered_answer_is_named_and_can_be_stopped() {
    let mut table = Table::new();
    table.ask();
    table.remember(2);
    assert_eq!(says(&row(&mut table)), ["Don't", "Remember: This game"]);
    table.duel().decline_target();
    table.duel().take_outbox();
    table.wait(0.0);

    table.receive();
    let answers = row(&mut table);
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].0, PromptAction::StopRemembered);
    let texts = CardTexts::default();
    assert_eq!(
        shelf_headline(&table.duel(), Lang::En, &texts).as_deref(),
        Some("Answering as remembered: No target")
    );
    table.duel().stop_remembered(true);
    assert_eq!(row(&mut table)[0].0, PromptAction::No);
}
