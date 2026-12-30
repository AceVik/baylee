//! Games that are over.

use super::super::moments::{seconds, written_day};
use super::super::seated::{named, rated, with_rating};
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::{
    Act, Block, Cell, Column, Control, Cx, Detail, Fact, Page, Phrase, Row, State, Table, Tone,
    kind,
};
use crate::i18n::{Lang, ai_name};
use crate::manage::asks::Sought;
use crate::manage::central::SeatedPlayer;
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

/// Who sat in a chair of `game`.
fn sat(cx: &Cx<'_>, game: &Game, chair: &Chair) -> String {
    let lang = cx.lang;
    if let Some(player) = seated(cx, game, chair) {
        return with_rating(lang, player);
    }
    let mind = chair
        .mind
        .as_ref()
        .map(|mind| ai_name(lang, mind).map_or_else(|| mind.clone(), str::to_owned));
    match (&chair.player, chair.sitter) {
        (Some(name), _) => name.clone(),
        (None, Sitter::House) => mind.unwrap_or_else(|| Phrase::SeatHouse.text(lang).to_owned()),
        (None, Sitter::Model) => {
            mind.unwrap_or_else(|| Phrase::ManageAiModel.text(lang).to_owned())
        }
        (None, Sitter::Person) => Phrase::ManageRankedPlayer.text(lang).to_owned(),
        (None, Sitter::Unknown) => Phrase::ManageNotRecorded.text(lang).to_owned(),
    }
}

/// What Central says of a ranked chair.
fn seated<'a>(cx: &Cx<'a>, game: &Game, chair: &Chair) -> Option<&'a SeatedPlayer> {
    (game.kind == Played::Ranked)
        .then(|| cx.seated(&game.id, usize::from(chair.seat)))
        .flatten()
}

/// A seat number still identifies a winner when names are withheld or identical.
fn winner(cx: &Cx<'_>, game: &Game, chair: &Chair, people: &[String], name: &str) -> String {
    let known = chair.player.is_some()
        || matches!(chair.sitter, Sitter::House | Sitter::Model)
        || seated(cx, game, chair).is_some_and(|p| p.display_name.is_some() || p.ai.is_some());
    if known && !name.trim().is_empty() && people.iter().filter(|n| *n == name).count() == 1 {
        return name.to_owned();
    }
    Phrase::ManageSeat.fill(cx.lang, &[&(u16::from(chair.seat) + 1).to_string()])
}

/// Those who sat in `game` and have a page: at the gateway, or at Central.
fn leads(cx: &Cx<'_>, game: &Game) -> Vec<Control> {
    game.chairs
        .iter()
        .filter_map(|chair| {
            if let Some(player) = seated(cx, game, chair) {
                return Some(Control::press(
                    named(cx.lang, player),
                    super::ladder::account(player.account),
                ));
            }
            let (name, account) = (chair.player.clone()?, chair.account_id.clone()?);
            Some(Control::press(name, Act::Open(Detail::Player(account))))
        })
        .collect()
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
    let ranked = games.iter().filter(|game| game.kind == Played::Ranked);
    cx.asks_who_sits(ranked.map(|game| game.id.as_str()));
    let rows = games
        .iter()
        .map(|game| {
            let at = game.ended_at.as_deref().unwrap_or(&game.started_at);
            let (how, tone) = end(lang, game.end);
            let people: Vec<String> = game
                .chairs
                .iter()
                .map(|chair| sat(cx, game, chair))
                .collect();
            let winners = game
                .chairs
                .iter()
                .zip(&people)
                .filter(|(chair, _)| chair.won)
                .map(|(chair, name)| winner(cx, game, chair, &people, name));
            let mut row = Row::new(
                game.id.clone(),
                vec![
                    Cell::ordered(cx.clock.said(lang, at), seconds(at).unwrap_or(0) as f64),
                    Cell::text(kind(lang, game.kind)),
                    Cell::text(super::format(lang, game.format.as_deref())),
                    Cell::text(people.join(", ")),
                    won_by(lang, winners),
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
            row.leads = leads(cx, game);
            row.opening(Act::Open(Detail::Game(Box::new(game.clone()))))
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

/// The day the finished games began on.
fn days(cx: &Cx<'_>) -> Control {
    let (lang, filters) = (cx.lang, &cx.desk.filters);
    let today = cx.clock.today_utc();
    let mut days = vec![
        (cx.text(Phrase::ManageAnyDay), None),
        (cx.text(Phrase::ManageToday), Some(today)),
        (cx.text(Phrase::ManageYesterday), Some(today - 1)),
    ];
    if let Some(day) = filters.day.filter(|day| *day < today - 1) {
        days.push((cx.clock.day(lang, day), Some(day)));
    }
    cx.choice(
        None,
        days.into_iter()
            .map(|(name, day)| (name, Act::Day(day), filters.day == day))
            .collect(),
    )
}

/// The finished games that are looked for, and whether there are more.
fn found(cx: &Cx<'_>) -> Result<(Vec<Game>, bool), State> {
    let filters = &cx.desk.filters;
    // An account's id is found too, else what is typed is a name.
    let typed = cx.desk.sought.trim();
    let account = uuid::Uuid::parse_str(typed).is_ok();
    let mut games: Vec<Game> = Vec::new();
    let mut before = None;
    let mut more = false;
    for page in 0..=cx.further("games") {
        let sought = Sought {
            kind: filters.kind,
            format: filters.format.clone(),
            player: account.then(|| typed.to_owned()),
            name: (!account && !typed.is_empty()).then(|| typed.to_owned()),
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
    Ok((games, more))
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
    controls.push(days(cx));
    controls.push(cx.find(Phrase::ManageFindFinished));

    let (games, more) = found(cx)?;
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
    let mut blocks = vec![Block::Table(Table {
        more,
        searched: true,
        ..table(cx, "games", &games)
    })];
    blocks.extend(cx.why_nameless());
    blocks.push(Block::Note(cx.text(Phrase::ManageNoChat), Tone::Quiet));
    Ok(blocks)
}

/// The tables of the decks: a game has at most eight chairs.
const DECKS: [&str; 8] = [
    "deck-1", "deck-2", "deck-3", "deck-4", "deck-5", "deck-6", "deck-7", "deck-8",
];

/// One finished game: how it went, who sat there and with which cards.
pub(super) fn game(cx: &Cx<'_>, game: &Game) -> Vec<Block> {
    let lang = cx.lang;
    if game.kind == Played::Ranked {
        cx.asks_who_sits([game.id.as_str()]);
    }
    let at = game.ended_at.as_deref().unwrap_or(&game.started_at);
    let (how, tone) = end(lang, game.end);
    let known = |cell: Cell| (cell != Cell::unknown(lang)).then_some(cell);
    let mut facts = vec![
        Fact::new(cx.text(Phrase::ManageKind), kind(lang, game.kind)),
        Fact::new(
            cx.text(Phrase::CheckFormat),
            super::format(lang, game.format.as_deref()),
        ),
        Fact::new(cx.text(Phrase::ManageEndedAt), cx.clock.said(lang, at)),
        Fact::new(cx.text(Phrase::ManageEndHow), how).meant(tone),
    ];
    facts.extend(
        known(Cell::length(lang, game.length_secs))
            .map(|cell| Fact::of(cx.text(Phrase::ManageLength), &cell)),
    );
    facts.extend(
        game.turns
            .map(|turns| Fact::new(cx.text(Phrase::ManageTurns), turns.to_string())),
    );
    facts.extend(
        game.build
            .as_ref()
            .map(|build| Fact::new(cx.text(Phrase::ManageBuild), build.clone())),
    );
    let mut blocks = vec![
        Block::Heading(
            game.chairs
                .iter()
                .map(|chair| match seated(cx, game, chair) {
                    Some(player) => named(lang, player),
                    None => sat(cx, game, chair),
                })
                .collect::<Vec<_>>()
                .join(" – "),
        ),
        Block::Facts(facts),
        Block::Table(chairs(cx, game)),
    ];
    if game.kind == Played::Ranked {
        blocks.extend(cx.why_nameless());
    }
    let question = Question::GameDecks {
        game: game.id.clone(),
    };
    let decks = match cx.at_gateway(question.clone()) {
        Ok(Answered::GameDecks(decks)) if decks.switched_off => {
            blocks.push(Block::Note(cx.text(Phrase::AdminSwitchedOff), Tone::Quiet));
            return blocks;
        }
        Ok(Answered::GameDecks(decks)) if decks.seated => {
            blocks.push(Block::Note(cx.text(Phrase::ManageDecksSeated), Tone::Quiet));
            return blocks;
        }
        Ok(Answered::GameDecks(decks)) => &decks.decks,
        Ok(_) => return blocks,
        // The game is not over; or its record is gone, for none is kept for ever,
        // and an older gateway tells none.
        Err(State::Refused(_, false)) => {
            let why = if cx.still_played(question) {
                Phrase::ManageStillPlayed
            } else {
                Phrase::ManageNoDecksKept
            };
            blocks.push(Block::Note(cx.text(why), Tone::Quiet));
            return blocks;
        }
        Err(state) => {
            blocks.push(Block::State(state));
            return blocks;
        }
    };
    let mut tables = DECKS
        .into_iter()
        .zip(decks)
        .enumerate()
        .map(|(seat, (id, deck))| {
            let who = game
                .chairs
                .iter()
                .find(|chair| usize::from(chair.seat) == seat)
                .map_or_else(
                    || Phrase::ManageSeat.fill(lang, &[&(seat + 1).to_string()]),
                    |chair| sat(cx, game, chair),
                );
            Block::Table(super::decks::table(cx, id, who, deck))
        });
    while let Some(first) = tables.next() {
        blocks.push(match tables.next() {
            Some(second) => super::halves(first, second),
            None => first,
        });
    }
    blocks
}

/// The chairs of a finished game.
fn chairs(cx: &Cx<'_>, game: &Game) -> Table {
    let lang = cx.lang;
    let ranked = game
        .chairs
        .iter()
        .any(|chair| seated(cx, game, chair).is_some());
    let rows = game
        .chairs
        .iter()
        .map(|chair| {
            let player = seated(cx, game, chair);
            let mut cells = vec![
                Cell::ordered(
                    (u16::from(chair.seat) + 1).to_string(),
                    f64::from(chair.seat),
                ),
                Cell::text(
                    player.map_or_else(|| sat(cx, game, chair), |player| named(lang, player)),
                ),
                if chair.won {
                    Cell::text(cx.text(Phrase::BookWon)).meant(Tone::Good)
                } else {
                    Cell::unknown(lang)
                },
                chair.colours.as_ref().map_or_else(
                    || Cell::unknown(lang),
                    |letters| Cell::text(super::colours(lang, letters)),
                ),
                chair
                    .commander
                    .as_ref()
                    .map_or_else(|| Cell::unknown(lang), Cell::text),
            ];
            if ranked {
                cells.push(
                    player
                        .and_then(|player| player.rating)
                        .map_or_else(|| Cell::unknown(lang), |of| Cell::text(rated(lang, of))),
                );
            }
            let row = Row::new(chair.seat.to_string(), cells);
            match (player, &chair.account_id) {
                (Some(player), _) => row.opening(super::ladder::account(player.account)),
                (None, Some(account)) => row.opening(Act::Open(Detail::Player(account.clone()))),
                (None, None) => row,
            }
        })
        .collect();
    let mut columns = vec![
        Column::text(cx.text(Phrase::ManageSeatNumber), 3.0).growing(0.1),
        Column::text(cx.text(Phrase::ProfilePlayer), 10.0).growing(1.4),
        Column::text(cx.text(Phrase::ManageWinner), 5.0).growing(0.2),
        Column::text(cx.text(Phrase::ManageColours), 6.0).growing(0.5),
        Column::text(cx.text(Phrase::BuildCommander), 9.0).growing(1.0),
    ];
    if ranked {
        columns.push(Column::text(cx.text(Phrase::ManageElo), 8.0).growing(0.6));
    }
    Table {
        id: "game-chairs",
        title: Some(cx.text(Phrase::ManageChairs)),
        about: 1,
        columns,
        rows,
        per_page: 8,
        searched: true,
        ..Table::default()
    }
}
