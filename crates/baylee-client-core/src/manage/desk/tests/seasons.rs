//! The seasons and the tasks' calendar: what stands first, and until when.

use super::super::sheet::{Key, Row};
use super::*;

/// Every row of the calendar, page after page.
fn calendar() -> Vec<Row> {
    let mut desk = turned(Section::Seasons, MadeUp::default());
    let mut rows = Vec::new();
    for to in 0.. {
        let table = "task-calendar";
        press(&mut desk, Act::Page { table, to });
        let blocks = desk.sheet(Lang::En, CLOCK, 0.0).blocks;
        let page = self::table(&blocks, table);
        rows.extend(page.rows.iter().cloned());
        if to + 1 == page.pages {
            break;
        }
    }
    rows
}

fn moments(rows: &[Row], column: usize) -> Vec<f64> {
    let moment = |row: &Row| match row.cells[column].key {
        Key::Number(at) => at,
        ref other => panic!("no moment: {other:?}"),
    };
    rows.iter().map(moment).collect()
}

#[test]
fn the_calendar_begins_with_what_runs_and_says_the_last_day() {
    let tasks = calendar();
    assert_eq!(tasks.len(), 34, "all of them");
    let (starts, ends) = (moments(&tasks, 1), moments(&tasks, 2));
    #[expect(clippy::cast_precision_loss, reason = "a moment of this century")]
    let over: Vec<bool> = ends.iter().map(|end| *end < NOW as f64).collect();
    assert!(over.is_sorted(), "what is over stands last: {over:?}");
    let first_over = over.iter().position(|over| *over).expect("one is over");
    assert!(first_over > 0, "one runs");
    assert!(starts[..first_over].is_sorted());
    assert!(starts[first_over..].iter().rev().is_sorted());

    // A Daily is one day long: it begins and ends on the same.
    let daily = Phrase::ChallengeDaily.text(Lang::En);
    let daily = tasks
        .iter()
        .find(|row| row.cells[0].text == daily)
        .expect("a Daily");
    assert_eq!(daily.cells[1].text, daily.cells[2].text);
}
