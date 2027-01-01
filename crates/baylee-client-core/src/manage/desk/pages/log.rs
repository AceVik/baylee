//! What went wrong at the gateway, added up by its kind, and its log.

use super::super::moments::seconds;
use super::super::{Answered, Question, Wanted};
use super::{
    Act, Block, Cell, Column, Control, Cx, Detail, Hue, Page, Phrase, Plot, Row, Section, Series,
    State, Table, Tone,
};
use crate::i18n::Lang;
use crate::manage::log::{self, ERROR_DAYS, Errors, Fault, FaultKind, Level};

/// The page.
pub(super) fn log(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[Phrase::ManageWhatFailed, Phrase::ManageLogTitle]));
    if cx.part() == 0 {
        controls.push(days(cx));
        errors(cx)
    } else {
        controls.push(levels(cx));
        controls.push(cx.find(Phrase::ManageFindLog));
        lines(cx)
    }
}

fn days(cx: &Cx<'_>) -> Control {
    let options = ERROR_DAYS.into_iter().map(|days| {
        let (phrase, count) = if days == 1 {
            (Phrase::ManageHours, 24)
        } else {
            (Phrase::ManagePeriod, usize::from(days))
        };
        (
            phrase.fill_count(cx.lang, count, &[&count.to_string()]),
            Act::ErrorDays(days),
            cx.desk.filters.error_days == days,
        )
    });
    cx.choice(None, options.collect())
}

fn levels(cx: &Cx<'_>) -> Control {
    let options = Level::ALL.into_iter().map(|level| {
        let phrase = match level {
            Level::Info => Phrase::ManageLogAll,
            Level::Warn => Phrase::ManageLogWarnings,
            Level::Error => Phrase::ManageLogErrors,
        };
        let chosen = cx.desk.filters.level == level;
        (cx.text(phrase), Act::Level(level), chosen)
    });
    cx.choice(None, options.collect())
}

fn errors(cx: &Cx<'_>) -> Page {
    let days = cx.desk.filters.error_days;
    let Answered::Errors(errors) = cx.at_gateway(Question::Errors { days })? else {
        return Err(State::Loading);
    };
    let mut page = Vec::new();
    if !errors.kinds.is_empty() {
        page.push(Block::Plot(over_time(cx, errors)));
    }
    page.push(Block::Table(kinds(cx, errors)));
    Ok(page)
}

/// How often something went wrong, a bar for each hour or day.
fn over_time(cx: &Cx<'_>, errors: &Errors) -> Plot {
    let from = seconds(&errors.from).unwrap_or(0);
    let step = i64::from(errors.step_secs);
    let at = |place: usize| from + step * i64::try_from(place).unwrap_or(0);
    let short = |at: i64| {
        if errors.days == 1 {
            cx.clock.hour(at)
        } else {
            let day = (at + i64::from(cx.clock.offset)).div_euclid(86_400);
            cx.clock.day(cx.lang, day)
        }
    };
    let series = [
        (FaultKind::Warn, Phrase::ManageWarningsWord, Hue::One),
        (FaultKind::Request, Phrase::ManageFailedRequests, Hue::Two),
        (FaultKind::Error, Phrase::ManageErrorsWord, Hue::Three),
    ];
    Plot {
        id: "errors-over-time",
        title: cx.text(Phrase::ManageOverTime),
        places: (0..errors.steps)
            .map(at)
            .map(|at| {
                let full = if errors.step_secs < 86_400 {
                    cx.clock.moment(cx.lang, at)
                } else {
                    short(at)
                };
                (full, short(at))
            })
            .collect(),
        clock: if errors.days == 1 {
            let places = (0..errors.steps).map(at);
            places.map(|at| cx.clock.of_day(at)).collect()
        } else {
            Vec::new()
        },
        along: cx.text(Phrase::ManageWhen),
        series: series
            .into_iter()
            .map(|(kind, name, hue)| {
                let of = errors.kinds.iter().filter(|fault| fault.kind == kind);
                let mut sums = vec![0_u64; errors.steps];
                for fault in of {
                    for (sum, times) in sums.iter_mut().zip(&fault.line) {
                        *sum = sum.saturating_add(*times);
                    }
                }
                Series::counts(cx.text(name), hue, &sums)
            })
            .collect(),
        ..Plot::default()
    }
}

fn kinds(cx: &Cx<'_>, errors: &Errors) -> Table {
    let lang = cx.lang;
    let moment = |text: &str| {
        seconds(text).map_or_else(
            || Cell::text(text),
            |at| Cell::ordered(cx.clock.moment(lang, at), at as f64),
        )
    };
    let rows = errors.kinds.iter().map(|fault| {
        let (kind, tone) = match fault.kind {
            FaultKind::Request => (Phrase::ManageFaultRequest, Tone::Bad),
            FaultKind::Warn => (Phrase::ManageWeightWarning, Tone::Warn),
            FaultKind::Error => (Phrase::ManageErrorWord, Tone::Bad),
        };
        Row {
            leads: lines_of(cx, fault).into_iter().collect(),
            ..Row::new(
                format!("{:?} {}", fault.kind, fault.said()),
                vec![
                    Cell::text(cx.text(kind)).meant(tone),
                    Cell::text(fault.said()),
                    Cell::count(lang, fault.times),
                    moment(&fault.first_at),
                    moment(&fault.last_at),
                    Cell::text(fault.builds.join(", ")),
                ],
            )
        }
    });
    Table {
        id: "errors",
        title: Some(cx.text(Phrase::ManageWhatFailed)),
        note: Some(cx.text(Phrase::ManageWhatFailedHow)),
        about: 1,
        columns: vec![
            Column::text(cx.text(Phrase::ManageKind), 7.0).growing(0.2),
            Column::text(cx.text(Phrase::ManageText), 16.0).growing(3.0),
            Column::number(cx.text(Phrase::ManageTimes), 6.0),
            Column::text(cx.text(Phrase::ManageFirstTime), 8.0)
                .growing(0.2)
                .spare(2),
            Column::text(cx.text(Phrase::ManageLastTime), 8.0)
                .growing(0.2)
                .spare(1),
            Column::text(cx.text(Phrase::ManageBuild), 5.0)
                .growing(0.2)
                .spare(3),
        ],
        rows: rows.collect(),
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNothingFailed)),
        ..Table::default()
    }
}

/// The press to the lines of the log that say `fault`.
fn lines_of(cx: &Cx<'_>, fault: &Fault) -> Option<Control> {
    let act = Act::Lines(fault.sought()?);
    Some(Control::press(cx.text(Phrase::ManageShowLines), act))
}

fn said_level(lang: Lang, level: Level) -> Cell {
    let (phrase, tone) = match level {
        Level::Error => (Phrase::ManageErrorWord, Tone::Bad),
        Level::Warn => (Phrase::ManageWeightWarning, Tone::Warn),
        Level::Info => (Phrase::ManageNoteWord, Tone::Quiet),
    };
    Cell::text(phrase.text(lang)).meant(tone)
}

fn lines(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let mut found = Vec::new();
    let mut before = None;
    let mut whole_since = None;
    for page in 0..=cx.further("log") {
        let wanted = Wanted::Gateway(Question::Log {
            level: cx.desk.filters.level,
            text: cx.desk.sought.clone(),
            before,
        });
        let answer = if page == 0 {
            cx.get(&wanted)?
        } else if let Some(answer) = cx.know(&wanted) {
            answer
        } else {
            break;
        };
        let Answered::Log(log) = answer else {
            break;
        };
        found.extend(&log.lines);
        before = log.next;
        if page == 0 {
            whole_since = log.whole_since.as_deref().and_then(seconds);
        }
        if before.is_none() {
            break;
        }
    }
    let rows = found.into_iter().map(|line| {
        let at = seconds(&line.at).unwrap_or(0);
        let key = format!("{} {}", line.at, line.part);
        let when = format!("{}:{:02}", cx.clock.moment(lang, at), at.rem_euclid(60));
        let mut row = Row::new(
            key.clone(),
            vec![
                Cell::ordered(when, at as f64),
                said_level(lang, line.level),
                Cell {
                    hint: Some(line.part.clone()),
                    ..Cell::text(log::short(&line.part))
                },
                Cell::text(line.said.clone()),
            ],
        )
        .opening(Act::Open(Detail::Line {
            section: Section::Log,
            under: None,
            table: "log",
            key: key.clone(),
        }));
        if matches!(&cx.desk.detail, Some(Detail::Line { table: "log", key: wanted, .. }) if *wanted == key) {
            row.replaces = Some(3);
            row.detail.push(Block::Code {
                lang: super::super::code::Language::Log,
                title: cx.text(Phrase::ManageLogTitle),
                text: format!("{} {} {}: {}", line.at, line.level.key().to_ascii_uppercase(), line.part, line.said),
            });
        }
        row
    });
    let table = Table {
        id: "log",
        title: Some(cx.text(Phrase::ManageLogTitle)),
        note: whole_since
            .map(|at| Phrase::ManageLogWhole.fill(lang, &[&cx.clock.moment(lang, at)])),
        about: 3,
        columns: vec![
            Column::text(cx.text(Phrase::ManageWhen), 9.0).growing(0.2),
            Column::text(cx.text(Phrase::ManageKind), 6.0).growing(0.1),
            Column::text(cx.text(Phrase::ManagePart), 8.0)
                .growing(0.3)
                .spare(1),
            Column::text(cx.text(Phrase::ManageText), 16.0).growing(4.0),
        ],
        rows: rows.collect(),
        per_page: 25,
        more: before.is_some(),
        searched: true,
        empty: Some(cx.text(Phrase::ManageNoLine)),
        ..Table::default()
    };
    Ok(vec![
        Block::Table(table),
        Block::Note(cx.text(Phrase::ManageLogNobody), Tone::Quiet),
    ])
}
