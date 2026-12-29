//! The pages of the machine and of the database: what is grave there, and what
//! an older gateway is never asked for.

use super::*;
use crate::manage::database::{Backup, Database};
use crate::manage::machine::{Machine, Verdict};
use crate::manage::server::Server;

const MACHINE: Wanted = Wanted::Gateway(Question::Machine);
const DATABASE: Wanted = Wanted::Gateway(Question::Database);

/// The page of `section` once `wanted` was answered so.
fn told(section: Section, wanted: &Wanted, answer: Answered) -> Vec<Block> {
    let mut desk = turned(section, MadeUp::default());
    desk.take(wanted, Ok(answer), 0.0);
    flat(desk.sheet(Lang::En, CLOCK, 0.0).blocks)
}

/// The parts, those side by side one by one.
fn flat(blocks: Vec<Block>) -> Vec<Block> {
    blocks
        .into_iter()
        .flat_map(|block| match block {
            Block::Halves(a, b) => flat(vec![*a, *b]),
            other => vec![other],
        })
        .collect()
}

fn machine() -> Machine {
    match MadeUp::default().answer(&MACHINE) {
        Ok(Answered::Machine(machine)) => *machine,
        other => panic!("no machine: {other:?}"),
    }
}

fn database() -> Database {
    match MadeUp::default().answer(&DATABASE) {
        Ok(Answered::Database(database)) => *database,
        other => panic!("no database: {other:?}"),
    }
}

fn server(desk: &Desk, hours: u16) -> Server {
    let wanted = Wanted::Gateway(Question::Server { hours });
    match desk.answers().of(&wanted).and_then(|slot| slot.answer()) {
        Some(Answered::Server(server)) => (**server).clone(),
        other => panic!("no server: {other:?}"),
    }
}

/// The tone of the fact `name`.
fn tone(blocks: &[Block], name: &str) -> Option<Tone> {
    blocks.iter().find_map(|block| match block {
        Block::Facts(facts) => facts
            .iter()
            .find(|fact| fact.name == name)
            .map(|fact| fact.tone),
        _ => None,
    })
}

fn hours_offered(desk: &Desk) -> Vec<(Act, bool)> {
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    sheet
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Choice { options, .. } => Some(
                options
                    .iter()
                    .map(|(_, act, chosen)| (act.clone(), *chosen))
                    .collect(),
            ),
            _ => None,
        })
        .expect("the hours are a choice")
}

fn asked(desk: &Desk) -> Vec<Wanted> {
    desk.sheet(Lang::En, CLOCK, 0.0).wants.into_iter().collect()
}

#[test]
fn what_is_full_or_too_heavy_is_said_so() {
    let blocks = told(
        Section::Server,
        &MACHINE,
        Answered::Machine(Box::new(machine())),
    );
    let gauges = blocks
        .iter()
        .find_map(|block| match block {
            Block::Gauges(gauges) => Some(gauges),
            _ => None,
        })
        .expect("what fills up");
    let of = |label: &str| {
        let gauge = gauges.iter().find(|gauge| gauge.label.contains(label));
        gauge.unwrap_or_else(|| panic!("no {label}: {gauges:?}"))
    };
    assert_eq!(of("System").tone, Tone::Plain);
    assert_eq!(of("Card images").tone, Tone::Warn, "87 % of the disk");
    assert_eq!(of("Memory").limit, Some(0.9));
    assert_eq!(of("Swap").limit, None);
    assert_eq!(tone(&blocks, "Restart of the machine"), Some(Tone::Warn));
    let engines = blocks
        .iter()
        .find_map(|block| match block {
            Block::Table(table) if table.id == "engines" => Some(table),
            _ => None,
        })
        .expect("the engines");
    let heavy: Vec<Tone> = engines.rows.iter().map(|row| row.cells[4].tone).collect();
    assert_eq!(heavy.iter().filter(|tone| **tone == Tone::Warn).count(), 1);
    assert!(engines.rows.iter().all(|row| row.opens.is_some()));
}

#[test]
fn a_certificate_is_as_grave_as_what_clients_make_of_it() {
    let with = |verdict: Verdict, days: i64| {
        let mut machine = machine();
        let certificate = machine.certificate.as_mut().expect("made up");
        certificate.verdict = verdict;
        certificate.until = super::super::moments::written(NOW + days * 86_400 + 60);
        let blocks = told(
            Section::Server,
            &MACHINE,
            Answered::Machine(Box::new(machine)),
        );
        tone(&blocks, "Certificate")
    };
    assert_eq!(with(Verdict::Good, 60), Some(Tone::Plain));
    assert_eq!(with(Verdict::Good, 14), Some(Tone::Plain));
    assert_eq!(with(Verdict::Good, 13), Some(Tone::Warn));
    assert_eq!(with(Verdict::Over, -1), Some(Tone::Bad));
    assert_eq!(with(Verdict::Name, 60), Some(Tone::Bad));
    assert_eq!(with(Verdict::Refused, 60), Some(Tone::Bad));
    assert_eq!(with(Verdict::Unreachable, 60), Some(Tone::Warn));
}

/// No news of a backup is no good news.
#[test]
fn a_backup_that_is_late_failed_or_unheard_of_is_said_so() {
    let with = |backup: Option<Backup>| {
        let told = Answered::Database(Box::new(Database {
            backup,
            ..database()
        }));
        self::told(Section::Database, &DATABASE, told)
    };
    let ago = |hours: i64| super::super::moments::written(NOW - hours * 3600);
    let made = |hours| Backup {
        at: ago(hours).expect("a moment"),
        ..Backup::default()
    };
    assert_eq!(
        tone(&with(Some(made(25))), "Last backup"),
        Some(Tone::Plain)
    );
    assert_eq!(tone(&with(Some(made(27))), "Last backup"), Some(Tone::Warn));
    let failed = with(Some(Backup {
        ok: false,
        good_at: ago(30),
        ..made(1)
    }));
    assert_eq!(tone(&failed, "Result"), Some(Tone::Bad));
    assert_eq!(tone(&failed, "Last backup"), Some(Tone::Warn));
    assert!(tone(&failed, "Last complete one").is_some());
    let untold = with(None);
    assert!(
        untold
            .iter()
            .any(|block| matches!(block, Block::Note(text, Tone::Warn) if text.contains("STAMP")))
    );
}

/// A week and 90 days are offered where the gateway says that it keeps them, and
/// one that does not is asked for a day at most, whatever was chosen elsewhere.
#[test]
fn an_older_gateway_is_asked_for_no_more_than_a_day() {
    let mut desk = turned(Section::Server, MadeUp::default());
    assert_eq!(hours_offered(&desk).len(), 5);
    press(&mut desk, Act::Hours(168));
    let week = Wanted::Gateway(Question::Server { hours: 168 });
    let day = Wanted::Gateway(Question::Server { hours: 24 });
    assert!(asked(&desk).contains(&week));

    let mut elsewhere = desk.put_away();
    elsewhere.opened(0.0);
    assert!(asked(&elsewhere).contains(&day) && !asked(&elsewhere).contains(&week));
    let mut older = server(&turned(Section::Server, MadeUp::default()), 24);
    older.kept_since = None;
    older.before.clear();
    elsewhere.take(&day, Ok(Answered::Server(Box::new(older))), 0.0);
    elsewhere.take(&MACHINE, Err(Trouble::Missing), 0.0);
    let offered = hours_offered(&elsewhere);
    assert_eq!(offered.len(), 3);
    assert_eq!(offered[2], (Act::Hours(24), true));
    assert!(!asked(&elsewhere).contains(&week));
    // And its page is the one it had: nothing says that something is missing.
    let blocks = elsewhere.sheet(Lang::En, CLOCK, 0.0).blocks;
    assert!(states(&blocks).is_empty(), "{:?}", states(&blocks));
    assert!(
        !flat(blocks)
            .iter()
            .any(|block| matches!(block, Block::Cores(_) | Block::Gauges(_)))
    );
}

/// One line has the day and the week before behind it, two have the day.
#[test]
fn a_chart_has_the_days_before_behind_it() {
    let desk = turned(Section::Server, MadeUp::default());
    let blocks = flat(desk.sheet(Lang::En, CLOCK, 0.0).blocks);
    let before = |id: &str| -> Vec<String> {
        let plot = blocks.iter().find_map(|block| match block {
            Block::Plot(plot) if plot.id == id => Some(plot),
            _ => None,
        });
        let plot = plot.unwrap_or_else(|| panic!("no chart {id}"));
        assert!(
            plot.before
                .iter()
                .all(|series| series.values.len() == plot.places.len())
        );
        plot.before
            .iter()
            .map(|series| series.name.clone())
            .collect()
    };
    assert_eq!(before("cpu"), ["Yesterday", "A week ago"]);
    assert_eq!(
        before("people"),
        ["Here now · Yesterday", "Games running · Yesterday"]
    );
}
