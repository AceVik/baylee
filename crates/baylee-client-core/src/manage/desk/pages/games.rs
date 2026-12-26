//! Games that are over.

use super::super::moments::{seconds, written_day};
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::{Act, Block, Cell, Column, Control, Cx, Detail, Page, Phrase, Row, Table, Tone, kind};
use crate::i18n::Lang;
use crate::manage::asks::Sought;
use crate::manage::games::{Chair, End, Game, Played, Sitter};

pub(super) fn end(lang: Lang, end: End) -> (&'static str, Tone) {
    let (phrase, tone) = match end {
        End::Won => (Phrase::BookWon, Tone::Plain),
        End::Drawn => (Phrase::RankedDrawn, Tone::Plain),
        End::GivenUp => (Phrase::ManageGivenUp, Tone::Plain),
        End::Abandoned => (Phrase::ManageAbandoned, Tone::Quiet),
        End::Closed => (Phrase::ManageEndClosed, Tone::Warn),
        End::CutOff => (Phrase::ManageCutOff, Tone::Bad),
        End::Other => (Phrase::ManageOtherEnd, Tone::Quiet),
    };
    (phrase.text(lang), tone)
}

/// Who sat in a chair.
fn sat(lang: Lang, chair: &Chair) -> String {
    match (&chair.player, chair.sitter) {
        (Some(name), _) => name.clone(),
        (None, Sitter::House) => Phrase::SeatHouse.text(lang).to_owned(),
        (None, Sitter::Model) => Phrase::ManageAiModel.text(lang).to_owned(),
        (None, Sitter::Person) => Phrase::ManageRankedPlayer.text(lang).to_owned(),
        (None, Sitter::Unknown) => Phrase::ManageNotRecorded.text(lang).to_owned(),
    }
}

/// Who won, by name.
pub(super) fn won_by(lang: Lang, names: impl Iterator<Item = String>) -> Cell {
    let names: Vec<String> = names.collect();
    if names.is_empty() {
        Cell::unknown(lang)
    } else {
        Cell::text(names.join(", "))
    }
}

/// A table of finished games.
pub(super) fn table(cx: &Cx<'_>, id: &'static str, games: &[Game]) -> Table {
    let lang = cx.lang;
    let rows = games
        .iter()
        .map(|game| {
            let at = game.ended_at.as_deref().unwrap_or(&game.started_at);
            let (how, tone) = end(lang, game.end);
            let people: Vec<String> = game.chairs.iter().map(|chair| sat(lang, chair)).collect();
            // Who has no name here is not said to have won: "a ranked player"
            // is both of them.
            let winners = game.chairs.iter().filter(|chair| {
                chair.won
                    && (chair.player.is_some()
                        || matches!(chair.sitter, Sitter::House | Sitter::Model))
            });
            let mut row = Row::new(
                game.id.clone(),
                vec![
                    Cell::ordered(cx.clock.said(lang, at), seconds(at).unwrap_or(0) as f64),
                    Cell::text(kind(lang, game.kind)),
                    Cell::text(super::format(lang, game.format.as_deref())),
                    Cell::text(people.join(", ")),
                    won_by(lang, winners.map(|chair| sat(lang, chair))),
                    Cell::text(how).meant(tone),
                    Cell::length(lang, game.length_secs),
                    game.turns.map_or_else(
                        || Cell::unknown(lang),
                        |turns| Cell::count(lang, u64::from(turns)),
                    ),
                    game.build
                        .as_ref()
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                ],
            );
            row.leads = game
                .chairs
                .iter()
                .filter_map(|chair| {
                    let (name, account) = (chair.player.clone()?, chair.account_id.clone()?);
                    Some(Control::press(name, Act::Open(Detail::Player(account))))
                })
                .collect();
            row
        })
        .collect();
    Table {
        id,
        about: 3,
        columns: vec![
            Column::text(cx.text(Phrase::ManageEndedAt), 7.0).growing(0.3),
            Column::text(cx.text(Phrase::ManageKind), 7.0)
                .growing(0.3)
                .spare(3),
            Column::text(cx.text(Phrase::CheckFormat), 8.0)
                .growing(0.5)
                .spare(4),
            Column::text(cx.text(Phrase::ManageTabPlayers), 12.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageWinner), 7.0)
                .growing(0.6)
                .spare(5),
            Column::text(cx.text(Phrase::ManageEndHow), 6.5).growing(0.5),
            Column::number(cx.text(Phrase::ManageLength), 6.0).spare(1),
            Column::number(cx.text(Phrase::ManageTurns), 4.5).spare(2),
            Column::text(cx.text(Phrase::ManageBuild), 4.5)
                .growing(0.2)
                .spare(6),
        ],
        rows,
        per_page: 15,
        empty: Some(cx.text(Phrase::ManageNotFound)),
        ..Table::default()
    }
}

pub(super) fn finished(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    let filters = &cx.desk.filters;
    let mut kinds = vec![(
        cx.text(Phrase::BrowseAll),
        Act::Kind(None),
        filters.kind.is_none(),
    )];
    kinds.extend(
        Played::ALL
            .into_iter()
            .filter(|kind| *kind != Played::Unknown)
            .map(|which| {
                (
                    kind(lang, which).to_owned(),
                    Act::Kind(Some(which)),
                    filters.kind == Some(which),
                )
            }),
    );
    controls.push(cx.choice(None, kinds));
    let today = cx.clock.today_utc();
    let mut days = vec![
        (cx.text(Phrase::ManageAnyDay), None),
        (cx.text(Phrase::ManageToday), Some(today)),
        (cx.text(Phrase::ManageYesterday), Some(today - 1)),
    ];
    if let Some(day) = filters.day.filter(|day| *day < today - 1) {
        days.push((cx.clock.day(lang, day), Some(day)));
    }
    controls.push(
        cx.choice(
            None,
            days.into_iter()
                .map(|(name, day)| (name, Act::Day(day), filters.day == day))
                .collect(),
        ),
    );
    controls.push(cx.find(Phrase::ManageFindFinished));

    let mut games: Vec<Game> = Vec::new();
    let mut before = None;
    let mut more = false;
    for page in 0..=cx.further("games") {
        let sought = Sought {
            kind: filters.kind,
            format: filters.format.clone(),
            player: Some(cx.desk.sought.trim().to_owned()).filter(|text| !text.is_empty()),
            day: filters.day.and_then(written_day),
            before: before.clone(),
        };
        let wanted = Wanted::Gateway(Question::Games(sought));
        let answer = if page == 0 {
            cx.get(&wanted)?
        } else if let Some(answer) = cx.know(&wanted) {
            answer
        } else {
            break;
        };
        let Answered::Games(answer) = answer else {
            break;
        };
        games.extend(answer.games.iter().cloned());
        before.clone_from(&answer.next);
        more = before.is_some();
        if !more {
            break;
        }
    }
    // The formats of what is listed, and the one that is chosen.
    let mut formats: Vec<String> = filters.format.iter().cloned().collect();
    for game in &games {
        if let Some(format) = &game.format
            && !formats.contains(format)
        {
            formats.push(format.clone());
        }
    }
    if formats.len() > 1 || filters.format.is_some() {
        formats.sort();
        let mut options = vec![(
            cx.text(Phrase::ManageAnyFormat),
            Act::Format(None),
            filters.format.is_none(),
        )];
        options.extend(formats.into_iter().map(|key| {
            (
                super::format(lang, Some(&key)),
                Act::Format(Some(key.clone())),
                filters.format.as_ref() == Some(&key),
            )
        }));
        controls.insert(1, cx.choice(None, options));
    }
    Ok(vec![
        Block::Table(Table {
            more,
            searched: true,
            ..table(cx, "games", &games)
        }),
        Block::Note(cx.text(Phrase::ManageRankedNoNames), Tone::Quiet),
    ])
}
