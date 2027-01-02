//! Cards, their blocks, how complete the sets are, and what people do with
//! the cards.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use super::super::moments::seconds;
use super::super::orders::Intent;
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::{
    Act, Block, COVERAGES, Cell, Column, Control, Cx, Detail, Higher, Lang, Page, Phrase, Row,
    State, Table, Tile, Tone, coverage, coverage_tone, danger, nothing, people,
};
use crate::manage::asks::{CARDS_A_PAGE, WANTED_A_PAGE};
use crate::manage::card_use::{CardList, CardUse, Use};
use crate::manage::cards::{Coverage, SetLine};
use crate::manage::sums::change;
use crate::manage::wanted_cards::{DeckSum, FormatSum, WantedCard, WantedCards, Which};

const A_PAGE: u32 = 50;

pub(super) fn cards(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[
        Phrase::ManageCardsFind,
        Phrase::ManageCardsBlocks,
        Phrase::ManageCardsSets,
    ]));
    match cx.part() {
        0 => {
            controls.push(cx.find(Phrase::ManageFindCard));
            search(cx)
        }
        1 => {
            controls.push(cx.find(Phrase::ManageFindBlock));
            blocks(cx)
        }
        _ => {
            controls.push(cx.find(Phrase::ManageFindSet));
            sets(cx)
        }
    }
}

fn search(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let text = cx.desk.sought.trim();
    if text.chars().count() < 2 {
        return Ok(vec![nothing(cx, Phrase::ManageFindCardHow)]);
    }
    let Answered::Cards(found) = cx.at_gateway(Question::Cards {
        text: text.to_owned(),
    })?
    else {
        return Err(State::Loading);
    };
    let rows = found
        .cards
        .iter()
        .map(|card| {
            let mut row = Row::new(
                card.card.to_string(),
                vec![
                    Cell::text(card.name.clone()),
                    Cell::text(card.set.to_uppercase()),
                    Cell::text(coverage(lang, card.coverage)).meant(coverage_tone(card.coverage)),
                    card.block.as_ref().map_or_else(
                        || Cell::unknown(lang),
                        |block| {
                            Cell::text(people::until(cx, block.until.as_deref())).meant(Tone::Bad)
                        },
                    ),
                ],
            );
            row.presses.push(match &card.block {
                Some(block) => Control::press(
                    cx.text(Phrase::ManageLiftBlock),
                    Act::Ask(Intent::LiftBlock {
                        block: block.id.clone(),
                        name: card.name.clone(),
                    }),
                ),
                None => danger(
                    cx,
                    Phrase::ManageBlock,
                    Act::Ask(Intent::BlockCard {
                        card: card.card,
                        name: card.name.clone(),
                    }),
                ),
            });
            row
        })
        .collect();
    let mut page = vec![Block::Table(Table {
        id: "cards",
        columns: vec![
            Column::text(cx.text(Phrase::ManageCard), 12.0).growing(2.0),
            Column::text(cx.text(Phrase::FilterKeySet), 4.0)
                .growing(0.3)
                .spare(1),
            Column::text(cx.text(Phrase::ManageCoverage), 9.0),
            Column::text(cx.text(Phrase::ManageIsBlocked), 9.0).spare(2),
        ],
        rows,
        per_page: 15,
        total: Some(found.total),
        searched: true,
        empty: Some(cx.text(Phrase::ManageNotFound)),
        ..Table::default()
    })];
    if found.total > found.cards.len() as u64 {
        page.push(Block::Note(cx.text(Phrase::ManageFindMore), Tone::Quiet));
    }
    Ok(page)
}

fn blocks(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let mut found = Vec::new();
    let mut total = 0;
    for page in 0..=cx.further("blocks") {
        let wanted = Wanted::Gateway(Question::Blocks {
            offset: page as u32 * A_PAGE,
        });
        let answer = if page == 0 {
            cx.get(&wanted)?
        } else if let Some(answer) = cx.know(&wanted) {
            answer
        } else {
            break;
        };
        let Answered::Blocks(answer) = answer else {
            break;
        };
        total = answer.total;
        found.extend(&answer.blocks);
    }
    let rows = found
        .iter()
        .map(|block| {
            let end = if let Some(lifted) = &block.lifted_at {
                let at = cx.clock.said(lang, lifted);
                match &block.lifted_by {
                    Some(by) => Phrase::ManageLiftedBy.fill(lang, &[&at, by]),
                    None => Phrase::ManageLifted.fill(lang, &[&at]),
                }
            } else {
                people::until(cx, block.until.as_deref())
            };
            let mut row = Row::new(
                block.id.clone(),
                vec![
                    Cell::text(block.name.clone()),
                    Cell::text(end).meant(if block.in_force {
                        Tone::Bad
                    } else {
                        Tone::Quiet
                    }),
                    Cell::text(block.reason.clone()),
                    Cell::ordered(
                        cx.clock.said(lang, &block.at),
                        seconds(&block.at).unwrap_or(0) as f64,
                    ),
                    block
                        .by
                        .as_ref()
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                ],
            );
            if block.in_force {
                row.presses.push(Control::press(
                    cx.text(Phrase::ManageLiftBlock),
                    Act::Ask(Intent::LiftBlock {
                        block: block.id.clone(),
                        name: block.name.clone(),
                    }),
                ));
            }
            row
        })
        .collect();
    Ok(vec![Block::Table(Table {
        id: "blocks",
        columns: vec![
            Column::text(cx.text(Phrase::ManageCard), 10.0).growing(1.4),
            Column::text(cx.text(Phrase::ManageHolds), 9.0),
            Column::text(cx.text(Phrase::ManageReason), 10.0)
                .growing(2.0)
                .spare(1),
            Column::text(cx.text(Phrase::ManageWhen), 7.0)
                .growing(0.3)
                .spare(2),
            Column::text(cx.text(Phrase::ManageBy), 6.0)
                .growing(0.4)
                .spare(3),
        ],
        rows,
        per_page: 15,
        total: Some(total),
        more: (found.len() as u64) < total,
        empty: Some(cx.text(Phrase::ManageNoBlock)),
        ..Table::default()
    })])
}

/// A set's name, by its code where this client knows none.
fn set_name(code: &str) -> String {
    code.to_uppercase()
}

fn set_cells(cx: &Cx<'_>, line: &SetLine) -> Vec<Cell> {
    let count = |count: u32| Cell::count(cx.lang, u64::from(count));
    vec![
        Cell::text(set_name(&line.code)),
        Cell::share(cx.lang, Some(line.share())),
        count(line.playable()),
        count(line.partial),
        count(line.unimplemented + line.absent),
        count(line.total),
    ]
}

fn pool(cx: &Cx<'_>, pool: &SetLine) -> Vec<Tile> {
    let count = |count: u32| cx.count(u64::from(count));
    let share = |part: u32| (pool.total > 0).then(|| f64::from(part) / f64::from(pool.total));
    vec![
        Tile::new(
            cx.text(Phrase::ManagePlayable),
            crate::manage::say::percent(cx.lang, pool.share()),
        )
        .metered(Some(pool.share()))
        .noted(Phrase::ManageOfTotal.fill(cx.lang, &[&count(pool.playable()), &count(pool.total)])),
        Tile::new(
            cx.text(Phrase::ManageCoverageImplemented),
            count(pool.implemented),
        )
        .metered(share(pool.implemented)),
        Tile::new(
            cx.text(Phrase::ManageCoverageGenerated),
            count(pool.generated),
        )
        .metered(share(pool.generated)),
        Tile::new(cx.text(Phrase::ManageCoveragePartial), count(pool.partial))
            .metered(share(pool.partial)),
        Tile::new(
            cx.text(Phrase::ManageNotPlayable),
            count(pool.unimplemented + pool.absent),
        )
        .metered(share(pool.unimplemented + pool.absent)),
    ]
}

fn sets(cx: &Cx<'_>) -> Page {
    let Answered::Sets(sets) = cx.at_gateway(Question::Sets)? else {
        return Err(State::Loading);
    };
    let rows = sets
        .sets
        .iter()
        .map(|line| {
            Row::new(line.code.clone(), set_cells(cx, line))
                .opening(Act::Open(Detail::Set(line.code.clone())))
        })
        .collect();
    Ok(vec![
        Block::Tiles(pool(cx, &sets.pool)),
        Block::Table(Table {
            id: "sets",
            columns: vec![
                Column::text(cx.text(Phrase::FilterKeySet), 5.0),
                Column::number(cx.text(Phrase::ManagePlayable), 8.0).growing(1.0),
                Column::number(cx.text(Phrase::ManageCardsPlayable), 7.0),
                Column::number(cx.text(Phrase::ManageCoveragePartial), 6.0).spare(2),
                Column::number(cx.text(Phrase::ManageCoverageAbsent), 6.0).spare(1),
                Column::number(cx.text(Phrase::ManageCardsAll), 6.0),
            ],
            rows,
            per_page: 15,
            empty: Some(cx.text(Phrase::ManageNotFound)),
            ..Table::default()
        }),
    ])
}

pub(super) fn set(cx: &Cx<'_>, code: &str) -> Page {
    let lang = cx.lang;
    let Answered::Set(set) = cx.at_gateway(Question::Set {
        code: code.to_owned(),
    })?
    else {
        return Err(State::Loading);
    };
    let rows = set
        .cards
        .iter()
        .map(|card| {
            let place = COVERAGES
                .iter()
                .position(|which| *which == card.coverage)
                .unwrap_or(0);
            Row::new(
                card.card.to_string(),
                vec![
                    Cell::text(card.name.clone()),
                    Cell {
                        tone: coverage_tone(card.coverage),
                        ..Cell::ordered(coverage(lang, card.coverage), place as f64)
                    },
                    card.note
                        .as_ref()
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                ],
            )
        })
        .collect();
    Ok(vec![
        Block::Heading(set_name(&set.set.code)),
        Block::Tiles(pool(cx, &set.set)),
        Block::Table(Table {
            id: "set",
            columns: vec![
                Column::text(cx.text(Phrase::ManageCard), 12.0).growing(1.4),
                Column::text(cx.text(Phrase::ManageCoverage), 9.0),
                Column::text(cx.text(Phrase::ManageMissingPart), 12.0)
                    .growing(2.0)
                    .spare(1),
            ],
            rows,
            per_page: 20,
            ..Table::default()
        }),
    ])
}

const fn list_name(list: CardList) -> Phrase {
    match list {
        CardList::Played => Phrase::ManageListPlayed,
        CardList::Won => Phrase::ManageListWon,
        CardList::Lost => Phrase::ManageListLost,
        CardList::Cast => Phrase::ManageListCast,
        CardList::Faults => Phrase::ManageListFaults,
        CardList::Never => Phrase::ManageListNever,
    }
}

pub(super) fn card_use(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    let filters = &cx.desk.filters;
    let ask = |page: usize| {
        Wanted::Gateway(Question::CardUse {
            days: cx.desk.days,
            list: filters.list,
            coverage: filters.coverage,
            offset: page as u32 * CARDS_A_PAGE,
        })
    };
    let lists = CardList::ALL
        .into_iter()
        .map(|list| {
            (
                cx.text(list_name(list)),
                Act::List(list),
                filters.list == list,
            )
        })
        .collect();
    controls.push(cx.choice(None, lists));
    controls.push(cx.find(Phrase::ManageFindHere));
    let Answered::CardUse(first) = cx.get(&ask(0))? else {
        return Err(State::Loading);
    };
    let mut found: Vec<_> = first.cards.iter().collect();
    for page in 1..=cx.further("card-use") {
        let Some(Answered::CardUse(next)) = cx.know(&ask(page)) else {
            break;
        };
        found.extend(&next.cards);
    }
    let mut page: Vec<Block> = cx.waiting(first.waiting).into_iter().collect();
    page.push(Block::Table(coverages(cx, first)));
    let acts = first.acts_since.is_some();
    let reports = first.reports_since.is_some();
    let rows = found
        .iter()
        .map(|card| {
            let mut cells = vec![
                Cell::text(card.name.clone()),
                Cell::text(coverage(lang, card.coverage)).meant(coverage_tone(card.coverage)),
            ];
            cells.extend(use_cells(cx, card.now, card.before, acts, reports));
            Row::new(card.card.to_string(), cells)
        })
        .collect();
    let mut columns = vec![
        Column::text(cx.text(Phrase::ManageCard), 12.0).growing(2.0),
        Column::text(cx.text(Phrase::ManageCoverage), 8.0)
            .growing(0.5)
            .spare(6),
    ];
    columns.extend(use_columns(cx, acts, reports));
    page.push(Block::Table(Table {
        id: "card-use",
        title: Some(cx.text(list_name(filters.list))),
        note: Some(Phrase::ManageShareFrom.fill(lang, &[&first.share_from.to_string()])),
        columns,
        rows,
        per_page: 15,
        total: Some(first.total),
        more: (found.len() as u64) < first.total,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }));
    page.extend(cx.since(Phrase::ManageCastSince, first.acts_since.as_deref()));
    Ok(page)
}

fn use_columns(cx: &Cx<'_>, acts: bool, reports: bool) -> Vec<Column> {
    let mut columns = vec![
        Column::number(cx.text(Phrase::RoomDecks), 5.0),
        Column::number(cx.text(Phrase::ManageChange), 5.5).spare(3),
        Column::number(cx.text(Phrase::ManageWinShare), 7.0),
        Column::number(cx.text(Phrase::ManageDecided), 6.0).spare(2),
    ];
    if acts {
        columns.push(Column::number(cx.text(Phrase::ManageCast), 5.5).spare(4));
        columns.push(Column::number(cx.text(Phrase::ManageUsed), 5.5).spare(5));
    }
    columns.push(Column::number(cx.text(Phrase::ManageCutOffGames), 6.5).spare(1));
    if reports {
        columns.push(Column::number(cx.text(Phrase::ManageReported), 6.0).spare(1));
    }
    columns
}

fn use_cells(cx: &Cx<'_>, now: Use, before: Use, acts: bool, reports: bool) -> Vec<Cell> {
    let lang = cx.lang;
    let mut cells = vec![
        Cell::count(lang, now.decks),
        Cell::change(lang, change(now.decks, before.decks), Higher::Neither),
        Cell::share(lang, now.share()),
        Cell::count(lang, now.decided),
    ];
    if acts {
        cells.push(Cell::count(lang, now.cast));
        cells.push(Cell::count(lang, now.used));
    }
    let faults = |count: u64| {
        let cell = Cell::count(lang, count);
        if count > 0 {
            cell.meant(Tone::Warn)
        } else {
            cell
        }
    };
    cells.push(faults(now.cut_off));
    if reports {
        cells.push(faults(now.reported));
    }
    cells
}

/// A column no room is wide enough for: a copy has it, and the row's own page.
const ONLY_COPIED: f32 = 1000.0;

/// The figures over the wanted cards.
fn wanted_tiles(cx: &Cx<'_>, told: &WantedCards, found: &[&WantedCard]) -> Block {
    let lang = cx.lang;
    let open = found.iter().filter(|card| Which::Open.holds(card)).count();
    let part = found.iter().filter(|card| Which::Part.holds(card)).count();
    let share = told.waiting.decks as f64 / told.stored.decks.max(1) as f64;
    let of =
        |some, all| Phrase::ManageOfTotal.fill(lang, &[&lang.grouped(some), &lang.grouped(all)]);
    let mut decks = Tile::new(
        cx.text(Phrase::ManageWantedDecks),
        lang.grouped(told.waiting.decks),
    );
    decks.meter = Some(share.clamp(0.0, 1.0) as f32);
    decks.note = Some(of(told.waiting.decks, told.stored.decks));
    let mut accounts = Tile::new(
        cx.text(Phrase::ManageWantedAccounts),
        lang.grouped(told.waiting.accounts),
    );
    accounts.note = Some(of(told.waiting.accounts, told.stored.accounts));
    let mut cards = Tile::new(cx.text(Phrase::ManageWantedOpen), lang.grouped(open as u64));
    cards.note = Some(Phrase::ManageWantedInPart.fill_count(lang, part, &[]));
    Block::Tiles(vec![cards, decks, accounts])
}

/// One wanted card. `most` is what the first of the list has.
fn wanted_row(lang: Lang, card: &WantedCard, sum: DeckSum, most: u64) -> Row {
    let named = |of: &FormatSum| {
        let name = super::format(lang, Some(&of.format));
        format!("{name} {}", lang.grouped(of.accounts))
    };
    let mut formats = Cell::text(
        card.formats
            .iter()
            .map(named)
            .collect::<Vec<_>>()
            .join(" \u{b7} "),
    );
    formats.copied = Some(
        card.formats
            .iter()
            .map(|of| format!("{}:{}", of.format, of.accounts))
            .collect::<Vec<_>>()
            .join(" "),
    );
    let mut how = match card.never {
        Some(_) => Cell::text(Phrase::CardNever.text(lang)).meant(Tone::Quiet),
        None if card.coverage == Coverage::Partial => {
            Cell::text(coverage(lang, card.coverage)).meant(Tone::Warn)
        }
        None => Cell::text(Phrase::ManageWantedMissing.text(lang)).meant(Tone::Bad),
    };
    how.copied = Some(
        card.never
            .clone()
            .unwrap_or_else(|| card.coverage.key().to_owned()),
    );
    let mut name = Cell::text(card.name.clone());
    name.card = Some(card.card);
    Row::new(
        card.card.to_string(),
        vec![
            Cell::text(card.oracle_id.clone()),
            name,
            Cell::text(card.set.to_uppercase()),
            how,
            Cell::count(lang, sum.accounts).barred(sum.accounts as f64 / most as f64),
            Cell::count(lang, sum.decks),
            formats,
        ],
    )
}

/// The cards the stored decks wait for. Its table is copied with the columns
/// `cargo run -p xtask -- wanted` reads, in this order.
pub(super) fn wanted(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    let filters = &cx.desk.filters;
    let ask = |page: usize| {
        Wanted::Gateway(Question::WantedCards {
            offset: page as u32 * WANTED_A_PAGE,
        })
    };
    let Answered::WantedCards(first) = cx.get(&ask(0))? else {
        return Err(State::Loading);
    };
    let mut found: Vec<&WantedCard> = first.cards.iter().collect();
    for page in 1..=cx.further("wanted-cards") {
        let Some(Answered::WantedCards(next)) = cx.know(&ask(page)) else {
            break;
        };
        found.extend(&next.cards);
    }
    let named = |which| match which {
        Which::Open => Phrase::ManageWantedOpen,
        Which::Part => Phrase::ManageWantedPart,
        Which::Never => Phrase::ManageWantedNever,
    };
    let lists = Which::ALL.into_iter().map(|which| {
        let here = filters.wanted == which;
        (cx.text(named(which)), Act::Waiting(which), here)
    });
    controls.push(cx.choice(None, lists.collect()));
    let chosen = filters.format.as_deref();
    let mut formats: BTreeSet<&str> = chosen.into_iter().collect();
    formats.extend(
        found
            .iter()
            .flat_map(|card| card.formats.iter().map(|of| &*of.format)),
    );
    if formats.len() > 1 || chosen.is_some() {
        let any = cx.text(Phrase::ManageAnyFormat);
        let mut options = vec![(any, Act::Format(None), chosen.is_none())];
        options.extend(formats.into_iter().map(|key| {
            (
                super::format(lang, Some(key)),
                Act::Format(Some(key.to_owned())),
                chosen == Some(key),
            )
        }));
        controls.push(cx.choice(None, options));
    }
    controls.push(cx.find(Phrase::ManageFindHere));

    let mut listed: Vec<(&WantedCard, DeckSum)> = found
        .iter()
        .filter(|card| filters.wanted.holds(card))
        .filter_map(|card| Some((*card, card.sum(chosen)?)))
        .collect();
    listed.sort_by_key(|(card, sum)| (Reverse(sum.accounts), Reverse(sum.decks), card.card));
    let most = listed.first().map_or(1, |(_, sum)| sum.accounts.max(1));
    let rows = listed
        .into_iter()
        .map(|(card, sum)| wanted_row(lang, card, sum, most))
        .collect();
    Ok(vec![
        wanted_tiles(cx, first, &found),
        Block::Table(Table {
            id: "wanted-cards",
            title: Some(cx.text(named(filters.wanted))),
            note: Some(cx.text(Phrase::ManageWantedHow)),
            about: 1,
            columns: vec![
                Column::text("Oracle ID", ONLY_COPIED).spare(u8::MAX),
                Column::text(cx.text(Phrase::ManageCard), 14.0).growing(2.0),
                Column::text(cx.text(Phrase::FilterKeySet), 4.5)
                    .growing(0.2)
                    .spare(4),
                Column::text(cx.text(Phrase::ManageCoverage), 8.0)
                    .growing(0.5)
                    .spare(3),
                Column::number(cx.text(Phrase::ManageAccounts), 6.0),
                Column::number(cx.text(Phrase::RoomDecks), 5.0).spare(1),
                Column::text(cx.text(Phrase::ManageFormats), 12.0)
                    .growing(1.5)
                    .spare(2),
            ],
            rows,
            per_page: 15,
            total: (first.total > found.len() as u64).then_some(first.total),
            more: (found.len() as u64) < first.total,
            empty: Some(cx.text(Phrase::ManageWantedNone)),
            ..Table::default()
        }),
    ])
}

/// Each coverage with how much of it is played. A row shows its cards alone.
fn coverages(cx: &Cx<'_>, sums: &CardUse) -> Table {
    let lang = cx.lang;
    let chosen = cx.desk.filters.coverage;
    let rows = sums
        .coverage
        .iter()
        .map(|line| {
            let this = chosen == Some(line.coverage);
            let share = (line.cards > 0).then_some(line.played as f64 / line.cards as f64);
            let mut cells = vec![
                Cell::text(coverage(lang, line.coverage)),
                Cell::count(lang, line.cards),
                Cell::count(lang, line.played),
                Cell::share(lang, share),
                Cell::change(
                    lang,
                    change(line.played, line.played_before),
                    Higher::Neither,
                ),
                Cell::count(lang, line.never),
            ];
            cells.push(Cell::share(lang, line.now.share()));
            cells.push({
                let cell = Cell::count(lang, line.now.cut_off);
                if line.now.cut_off > 0 {
                    cell.meant(Tone::Warn)
                } else {
                    cell
                }
            });
            let mut row = Row::new(line.coverage.key(), cells);
            row.chosen = this;
            row.opening(Act::Coverage((!this).then_some(line.coverage)))
        })
        .collect();
    Table {
        id: "coverage",
        title: Some(cx.text(Phrase::ManageCoverageUse)),
        note: Some(cx.text(Phrase::ManageCoverageHow)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageCoverage), 9.0).growing(2.0),
            Column::number(cx.text(Phrase::ManageCardsAll), 5.5).spare(2),
            Column::number(cx.text(Phrase::ManageCardsPlayed), 5.5),
            Column::number(cx.text(Phrase::ManageShare), 6.0),
            Column::number(cx.text(Phrase::ManageChange), 5.5).spare(4),
            Column::number(cx.text(Phrase::ManageCardsNever), 6.0).spare(3),
            Column::number(cx.text(Phrase::ManageWinShare), 7.0).spare(5),
            Column::number(cx.text(Phrase::ManageCutOffGames), 6.5).spare(6),
        ],
        rows,
        per_page: 6,
        searched: true,
        ..Table::default()
    }
}
