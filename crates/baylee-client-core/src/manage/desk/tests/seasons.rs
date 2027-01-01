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

#[test]
fn only_a_published_daily_or_weekly_can_be_withdrawn() {
    use central_api::admin::client::Change;
    let rows = calendar();
    for row in &rows {
        let task = [Phrase::ChallengeDaily, Phrase::ChallengeWeekly]
            .iter()
            .any(|p| row.cells[0].text == p.text(Lang::En));
        let published = row.cells[3].text == Phrase::ManageStandsPublished.text(Lang::En);
        assert_eq!(row.presses.len(), usize::from(task && published));
    }
    let mut desk = turned(Section::Seasons, MadeUp::default());
    let row = rows.iter().find(|r| !r.presses.is_empty()).unwrap();
    press(&mut desk, row.opens.clone().unwrap());
    let Control::Press { act, .. } = &row.presses[0] else {
        panic!()
    };
    assert!(press(&mut desk, act.clone()).is_empty());
    assert!(press(&mut desk, Act::Go).is_empty());
    let effects = desk.press(Act::Go, &row.key, Lang::En, CLOCK, 0.);
    assert!(matches!(effects.as_slice(),
        [Effect::Do(Deed::Central(Change::WithdrawTask { task }))]
        if crate::manage::central::written(*task) == row.key));
}

#[test]
fn only_the_current_season_can_end_and_the_review_explains_the_gap() {
    use central_api::admin::client::Change;
    let mut desk = turned(Section::Seasons, MadeUp::default());
    let sheet = desk.sheet(Lang::En, CLOCK, 0.);
    let seasons = table(&sheet.blocks, "ladder-seasons");
    assert!(
        !words(&desk, Lang::En)
            .iter()
            .any(|w| w == Phrase::CentralBegin.text(Lang::En))
    );
    assert!(seasons.rows[1].presses.is_empty());
    let current = &seasons.rows[0];
    let Control::Press { act, .. } = &current.presses[0] else {
        panic!()
    };
    press(&mut desk, act.clone());
    let review = desk.asked().unwrap().said(Lang::En);
    assert!(
        review
            .body
            .iter()
            .any(|line| line == Phrase::CentralGap.text(Lang::En))
    );
    assert!(
        desk.press(Act::Go, &seasons.rows[1].key, Lang::En, CLOCK, 0.)
            .is_empty()
    );
    let effects = desk.press(Act::Go, &current.key, Lang::En, CLOCK, 0.);
    assert!(matches!(effects.as_slice(),
        [Effect::Do(Deed::Central(Change::EndSeason { season }))]
        if crate::manage::central::written(*season) == current.key));
}
