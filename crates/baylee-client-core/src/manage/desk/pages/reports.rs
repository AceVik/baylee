//! Keep the author and the model warning outside the report's own words.

use super::super::orders::{Intent, report_state};
use super::super::wanted::{AtCentral, REPORTS_A_PAGE, Wanted};
use super::super::{Answered, Detail};
use super::{
    Act, Block, Cell, Column, Control, Cx, Fact, Page, Phrase, Row, State, Table, Tone, fact,
};
use crate::manage::central::{Answer, Id, Report, ReportState, written};

mod inbox;
mod model;
mod query;
pub(super) use inbox::attachment;
pub(in crate::manage::desk) use model::request_previews;

const STATES: [ReportState; 6] = [
    ReportState::New,
    ReportState::Triaged,
    ReportState::InProgress,
    ReportState::Resolved,
    ReportState::WontFix,
    ReportState::Duplicate,
];

const fn tone(state: ReportState) -> Tone {
    match state {
        ReportState::New => Tone::Warn,
        ReportState::InProgress | ReportState::Triaged => Tone::Plain,
        ReportState::Resolved => Tone::Good,
        ReportState::WontFix | ReportState::Duplicate | ReportState::Unknown => Tone::Quiet,
    }
}

fn kind(cx: &Cx<'_>, kind: &str) -> String {
    match kind {
        "bug" => cx.text(Phrase::ManageReportBug),
        "improvement" => cx.text(Phrase::ManageReportImprovement),
        "feedback" => cx.text(Phrase::ManageReportFeedback),
        "crash" => cx.text(Phrase::ManageReportCrash),
        "other" => cx.text(Phrase::ManageReportOther),
        other => other.to_owned(),
    }
}

fn priority(cx: &Cx<'_>, priority: Option<&str>) -> Cell {
    let (place, phrase, tone) = match priority {
        Some("critical") => (3.0, Phrase::ManagePriorityCritical, Tone::Bad),
        Some("high") => (2.0, Phrase::ManagePriorityHigh, Tone::Warn),
        Some("normal") => (1.0, Phrase::ManagePriorityNormal, Tone::Plain),
        Some("low") => (0.0, Phrase::ManagePriorityLow, Tone::Quiet),
        Some(other) => return Cell::text(other),
        None => return Cell::unknown(cx.lang),
    };
    Cell::ordered(cx.text(phrase), place).meant(tone)
}

pub(super) fn reports(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    if let Some(page) = inbox::list(cx, controls) {
        return page;
    }
    let lang = cx.lang;
    let chosen = cx.desk.filters.reports;
    let mut states = vec![(
        cx.text(Phrase::BrowseAll),
        Act::Reports(None),
        chosen.is_none(),
    )];
    states.extend(STATES.into_iter().map(|state| {
        (
            report_state(lang, state).to_owned(),
            Act::Reports(Some(state)),
            chosen == Some(state),
        )
    }));
    controls.push(cx.choice(None, states));
    controls.push(cx.find(Phrase::ManageFindReport));
    let mut found: Vec<&Report> = Vec::new();
    let mut total = 0;
    for page in 0..=cx.further("reports") {
        let wanted = Wanted::Central(AtCentral::Reports {
            state: chosen,
            text: cx.desk.sought.trim().to_owned(),
            offset: page as u32 * REPORTS_A_PAGE,
        });
        let answer = if page == 0 {
            cx.get(&wanted)?
        } else if let Some(answer) = cx.know(&wanted) {
            answer
        } else {
            break;
        };
        let Answered::Central(answer) = answer else {
            break;
        };
        let Answer::Reports {
            reports,
            total: all,
        } = &**answer
        else {
            break;
        };
        found.extend(reports);
        total = *all;
    }
    let rows = found
        .iter()
        .map(|report| {
            Row::new(
                written(report.id),
                vec![
                    Cell::ordered(
                        cx.clock.moment(lang, report.created_at),
                        report.created_at as f64,
                    ),
                    Cell::text(report_state(lang, report.status)).meant(tone(report.status)),
                    Cell::text(kind(cx, &report.kind)),
                    model::preview(cx, report),
                    priority(cx, report.priority.as_deref()),
                    report
                        .build
                        .as_ref()
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                    Cell::count(lang, u64::from(report.notes)),
                ],
            )
            .opening(Act::Open(Detail::Report(report.id)))
        })
        .collect();
    Ok(vec![Block::Table(Table {
        id: "reports",
        about: 3,
        columns: vec![
            Column::text(cx.text(Phrase::ManageReceivedAt), 7.0).growing(0.3),
            Column::text(cx.text(Phrase::ManageState), 7.0).growing(0.3),
            Column::text(cx.text(Phrase::ManageKind), 7.0)
                .growing(0.3)
                .spare(2),
            Column::text(cx.text(Phrase::ManageText), 14.0).growing(3.0),
            Column::text(cx.text(Phrase::ManagePriority), 6.0)
                .growing(0.2)
                .spare(1),
            Column::text(cx.text(Phrase::ManageBuild), 5.0)
                .growing(0.2)
                .spare(3),
            Column::number(cx.text(Phrase::ManageNotes), 5.0).spare(4),
        ],
        rows,
        per_page: 15,
        total: Some(total),
        more: (found.len() as u64) < total,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNotFound)),
        ..Table::default()
    })])
}

pub(super) fn report(cx: &Cx<'_>, id: Id) -> Page {
    if let Some(page) = inbox::detail(cx, id) {
        return page;
    }
    let Answered::Central(answer) = cx.at_central(AtCentral::Report(id))? else {
        return Err(State::Loading);
    };
    let Answer::Report { report: page } = &**answer else {
        return Err(State::Loading);
    };
    Ok(body(cx, id, page))
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
fn body(cx: &Cx<'_>, id: Id, page: &crate::manage::central::ReportPage) -> Vec<Block> {
    let lang = cx.lang;
    let report = &page.report;
    let states = STATES
        .into_iter()
        .map(|state| {
            let act = if state == report.status {
                // It is in it already.
                Act::Cancel
            } else {
                Act::Ask(Intent::ReportState {
                    report: id,
                    state,
                    revision: report.revision,
                })
            };
            (
                report_state(lang, state).to_owned(),
                act,
                state == report.status,
            )
        })
        .collect();
    let mut facts = vec![
        Fact::new(cx.text(Phrase::ManageKind), kind(cx, &report.kind)),
        Fact::new(
            cx.text(Phrase::ManagePriority),
            priority(cx, report.priority.as_deref()).text,
        ),
        Fact::new(
            cx.text(Phrase::ManageReceivedAt),
            cx.clock.moment(lang, report.created_at),
        ),
        Fact::new(
            cx.text(Phrase::ManageChangedLast),
            cx.clock.moment(lang, report.updated_at),
        ),
        Fact::new(cx.text(Phrase::ManageOneGateway), report.gateway.clone()),
    ];
    facts.extend(fact(cx, Phrase::ManageBuild, report.build.clone()));
    facts.extend(fact(cx, Phrase::ManageGame, page.game.clone()));
    if !report.labels.is_empty() {
        facts.push(Fact::new(
            cx.text(Phrase::ManageLabels),
            report.labels.join(", "),
        ));
    }
    facts.extend(fact(
        cx,
        Phrase::ManageIssue,
        report.issue.map(|issue| format!("#{issue}")),
    ));
    facts.push(Fact::new(
        cx.text(Phrase::ManageRecord),
        cx.text(if report.has_record {
            Phrase::ActAnswerYes
        } else {
            Phrase::ActAnswerNo
        }),
    ));
    let mut blocks = vec![Block::Controls(vec![
        cx.choice(Some(Phrase::ManageState), states),
        Control::press(
            cx.text(Phrase::ManageNoteAdd),
            Act::Ask(Intent::ReportNote { report: id }),
        ),
    ])];
    let text = if let Some((warning, body)) = model::split(&page.text) {
        blocks.push(Block::Words {
            label: cx.text(Phrase::ManageAiModel),
            text: warning.to_owned(),
        });
        body
    } else {
        &page.text
    };
    blocks.push(Block::Words {
        label: cx.text(Phrase::ManageReportAuthor),
        text: text.to_owned(),
    });
    blocks.push(Block::Facts(facts));
    if let Some(commit) = &page.commit {
        blocks.push(Block::Code {
            lang: super::super::code::Language::Plain,
            title: cx.text(Phrase::ManageBuild),
            text: commit.clone(),
        });
    }
    if report.crash.is_some() || page.crash_location.is_some() {
        blocks.push(Block::Code {
            lang: super::super::code::Language::Rust,
            title: cx.text(Phrase::ManageReportCrash),
            text: [report.crash.as_deref(), page.crash_location.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n"),
        });
    }
    for note in &page.notes {
        let whose = if note.by_token {
            Phrase::ManageNoteByProgram
        } else if note.own {
            Phrase::ManageNoteByYou
        } else {
            Phrase::ManageNoteByOther
        };
        blocks.push(Block::Heading(format!(
            "{} · {}",
            cx.text(whose),
            cx.clock.moment(lang, note.at)
        )));
        blocks.push(Block::Prose {
            text: note.text.clone(),
        });
    }
    blocks
}
