//! The cards of a deck: one a finished game was played with, or one an account
//! keeps.

use super::super::{Answered, Question};
use super::{Block, Cell, Column, Cx, Fact, Page, Phrase, Row, State, Table, format};
use crate::manage::desk::moments::seconds;
use crate::manage::games::DeckLines;

/// How many cards the `lines` name.
pub(super) fn count(lines: &[String]) -> u64 {
    lines.iter().map(|line| split(line).0).sum()
}

/// `4 Forest` as the number and the name.
fn split(line: &str) -> (u64, &str) {
    line.split_once(' ')
        .and_then(|(count, name)| Some((count.parse().ok()?, name)))
        .unwrap_or((1, line))
}

/// A deck as a table: the commanders, the deck, the sideboard.
pub(super) fn table(cx: &Cx<'_>, id: &'static str, title: String, deck: &DeckLines) -> Table {
    let lang = cx.lang;
    let parts = [
        (Phrase::BuildCommander, &deck.commanders),
        (Phrase::ChairDeck, &deck.cards),
        (Phrase::CardSide, &deck.sideboard),
    ];
    let rows = parts
        .into_iter()
        .enumerate()
        .flat_map(|(part, (name, lines))| {
            let part_name = cx.text(name);
            lines.iter().enumerate().map(move |(at, line)| {
                let (count, card) = split(line);
                Row::new(
                    format!("{part}-{at}"),
                    vec![
                        Cell::count(lang, count),
                        Cell::text(card.to_owned()),
                        Cell::ordered(part_name.clone(), part as f64),
                    ],
                )
            })
        })
        .collect();
    let cards = count(&deck.commanders) + count(&deck.cards);
    Table {
        id,
        title: Some(title),
        about: 1,
        columns: vec![
            Column::number(cx.text(Phrase::FilterCount), 3.5).growing(0.1),
            Column::text(cx.text(Phrase::ManageCard), 12.0).growing(2.0),
            Column::text(cx.text(Phrase::ChairDeck), 6.0).growing(0.5),
        ],
        rows,
        per_page: 15,
        note: Some(format!(
            "{}: {}",
            cx.text(Phrase::ManageCardsInDeck),
            cx.count(cards)
        )),
        empty: Some(cx.text(Phrase::ManageNoDecksKept)),
        ..Table::default()
    }
}

/// One deck of an account's.
pub(super) fn deck(cx: &Cx<'_>, player: &str, deck: &str) -> Page {
    let question = Question::PlayerDecks {
        id: player.to_owned(),
    };
    let Answered::PlayerDecks(kept) = cx.at_gateway(question)? else {
        return Err(State::Loading);
    };
    let Some(deck) = kept.decks.iter().find(|kept| kept.id == deck) else {
        return Ok(vec![super::nothing(cx, Phrase::ManageNotFound)]);
    };
    Ok(vec![
        Block::Heading(deck.name.clone()),
        Block::Facts(vec![
            Fact::new(
                cx.text(Phrase::CheckFormat),
                format(cx.lang, Some(&deck.format)),
            ),
            Fact::new(
                cx.text(Phrase::VersionSavedAt),
                seconds(&deck.updated_at).map_or_default(|at| cx.clock.moment(cx.lang, at)),
            ),
        ]),
        Block::Table(table(
            cx,
            "deck",
            cx.text(Phrase::ManageCardsAll),
            &deck.lines,
        )),
    ])
}
