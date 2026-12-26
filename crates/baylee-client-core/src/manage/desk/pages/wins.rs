//! Who wins: the balance of the game, and the AIs.

use super::super::{Answered, Question};
use super::{
    Act, Block, Cell, Column, Control, Cx, Higher, Hue, Page, Phrase, Plot, Row, Scale, Series,
    Shape, State, Table, Tile, Tone, ai_kind, change, halves,
};
use crate::manage::balance::{Balance, Sums, TurnEnds};
use crate::manage::say;
use crate::manage::sums::Share;

/// The change of a share in points of a hundred, not as a share of itself:
/// from 50 to 53 % is three.
fn moved(now: Option<Share>, before: Option<Share>) -> Option<f64> {
    Some(now?.share()? - before?.share()?)
}

/// The same in words.
fn points(cx: &Cx<'_>, by: Option<f64>) -> Cell {
    by.map_or_else(
        || Cell::unknown(cx.lang),
        |by| {
            let sign = if (by * 1000.0).round() == 0.0 {
                "±"
            } else if by > 0.0 {
                "+"
            } else {
                "\u{2212}"
            };
            let size = say::number(cx.lang, (by.abs() * 1000.0).round() / 10.0);
            Cell::number(
                Phrase::ManagePoints.fill(cx.lang, &[&format!("{sign}{size}")]),
                by,
            )
            .meant(Tone::Quiet)
        },
    )
}

fn shares(
    cx: &Cx<'_>,
    id: &'static str,
    title: Phrase,
    name: Phrase,
    lines: Vec<(String, Share, Option<Share>)>,
) -> Block {
    let rows = lines
        .into_iter()
        .map(|(name, now, before)| {
            let [share, games] = cx.share_cells(now);
            Row::new(
                name.clone(),
                vec![
                    Cell::text(name),
                    share,
                    points(cx, moved(Some(now), before)),
                    games,
                ],
            )
        })
        .collect();
    Block::Table(Table {
        id,
        title: Some(cx.text(title)),
        columns: vec![
            Column::text(cx.text(name), 9.0),
            Column::number(cx.text(Phrase::ManageWinShare), 7.0),
            Column::number(cx.text(Phrase::ManageChange), 6.5).spare(1),
            Column::number(cx.text(Phrase::ManageGames), 5.0),
        ],
        rows,
        per_page: 8,
        empty: Some(cx.text(Phrase::ManageTooFew)),
        ..Table::default()
    })
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
pub(super) fn balance(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let only = cx.desk.filters.people_only;
    controls.push(cx.choice(
        None,
        vec![
            (
                cx.text(Phrase::ManageAllGames),
                Act::PeopleOnly(false),
                !only,
            ),
            (
                cx.text(Phrase::ManagePeopleOnly),
                Act::PeopleOnly(true),
                only,
            ),
        ],
    ));
    let Answered::Balance(balance) = cx.at_gateway(Question::Balance {
        days: cx.desk.days,
        people_only: only,
    })?
    else {
        return Err(State::Loading);
    };
    let lang = cx.lang;
    let (now, was) = (&balance.now, &balance.before);
    let found = |key: &str, of: &[(String, Share)]| {
        of.iter()
            .find(|(name, _)| name == key)
            .map(|(_, share)| *share)
    };
    let listed = |of: fn(&Sums) -> Vec<(String, Share)>, say: &dyn Fn(&str) -> String| {
        let before = of(was);
        of(now)
            .into_iter()
            .map(|(key, share)| (say(&key), share, found(&key, &before)))
            .collect::<Vec<_>>()
    };
    let as_it_is = |name: &str| name.to_owned();
    let formats = listed(
        |sums| {
            sums.began_by_format
                .iter()
                .map(|line| (line.format.clone().unwrap_or("?".into()), line.share))
                .collect()
        },
        &|key| super::format(lang, (key != "?").then_some(key)),
    );
    let colours = listed(
        |sums| {
            sums.colours
                .iter()
                .map(|line| (line.colours.clone(), line.share))
                .collect()
        },
        &|letters| super::colours(lang, letters),
    );
    let commanders = listed(
        |sums| {
            sums.commanders
                .iter()
                .map(|line| (line.name.clone(), line.share))
                .collect()
        },
        &as_it_is,
    );
    let sizes = listed(
        |sums| {
            sums.deck_sizes
                .iter()
                .map(|line| {
                    let name = match line.to {
                        Some(to) if to == line.from => line.from.to_string(),
                        Some(to) => format!("{}–{to}", line.from),
                        None => format!("{}+", line.from),
                    };
                    (name, line.share)
                })
                .collect()
        },
        &as_it_is,
    );
    let mut page: Vec<Block> = cx.waiting(balance.waiting).into_iter().collect();
    page.push(Block::Tiles(tiles(cx, balance)));
    page.push(Block::Plot(turns(cx, &now.turns)));
    let sizes = shares(
        cx,
        "deck-sizes",
        Phrase::ManageDeckSizes,
        Phrase::ManageCardsInDeck,
        sizes,
    );
    page.push(if balance.began_since.is_some() {
        halves(
            shares(
                cx,
                "began",
                Phrase::ManageBeganByFormat,
                Phrase::CheckFormat,
                formats,
            ),
            sizes,
        )
    } else {
        sizes
    });
    page.push(halves(
        shares(
            cx,
            "colour-wins",
            Phrase::ManageColours,
            Phrase::ManageColour,
            colours,
        ),
        shares(
            cx,
            "commander-wins",
            Phrase::ManageCommanders,
            Phrase::FormatCommander,
            commanders,
        ),
    ));
    page.push(Block::Note(
        Phrase::ManageShareFrom.fill(lang, &[&balance.share_from.to_string()]),
        Tone::Quiet,
    ));
    page.extend(cx.since(Phrase::ManageBeganSince, balance.began_since.as_deref()));
    Ok(page)
}

fn tiles(cx: &Cx<'_>, balance: &Balance) -> Vec<Tile> {
    let lang = cx.lang;
    let (now, was) = (&balance.now, &balance.before);
    let mut tiles = vec![
        Tile::new(cx.text(Phrase::ManageGames), cx.count(now.games)).against(change(
            lang,
            crate::manage::sums::change(now.games, was.games),
            Higher::Better,
        )),
    ];
    if balance.began_since.is_some() {
        let began = now.began.and_then(Share::share);
        let games = now.began.map_or(0, |share| share.games);
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageBegan),
                began.map_or_else(|| "–".to_owned(), |share| say::percent(lang, share)),
            )
            .metered(began)
            .noted(if began.is_some() {
                Phrase::ManageOfGames.fill(lang, &[&cx.count(games)])
            } else {
                cx.text(Phrase::ManageTooFew)
            }),
        );
    }
    let ends = |turns: &[TurnEnds]| -> (u64, u64) {
        turns.iter().fold((0, 0), |(all, given_up), turn| {
            (
                all + turn.won + turn.drawn + turn.given_up + turn.other,
                given_up + turn.given_up,
            )
        })
    };
    // The turn by which half of the games were over.
    let half = |turns: &[TurnEnds]| {
        let all = ends(turns).0;
        let mut over = 0;
        turns
            .iter()
            .find(|turn| {
                over += turn.won + turn.drawn + turn.given_up + turn.other;
                over * 2 >= all && all > 0
            })
            .map(|turn| turn.turn)
    };
    let by = half(&now.turns)
        .zip(half(&was.turns))
        .and_then(|(now, was)| crate::manage::sums::change(u64::from(now), u64::from(was)));
    tiles.push(
        Tile::new(
            cx.text(Phrase::ManageHalfOver),
            half(&now.turns).map_or_else(|| "–".to_owned(), |turn| turn.to_string()),
        )
        .against(change(lang, by, Higher::Neither)),
    );
    let (all, given_up) = ends(&now.turns);
    let share = Share {
        games: all,
        won: given_up,
    };
    tiles.push(
        Tile::new(cx.text(Phrase::ManageGivenUp), cx.count(given_up)).noted(say::or_unknown(
            lang,
            share.share(),
            say::percent,
        )),
    );
    tiles
}

/// On which turn the games ended, and how.
fn turns(cx: &Cx<'_>, turns: &[TurnEnds]) -> Plot {
    let line = |name: Phrase, hue: Hue, of: fn(&TurnEnds) -> u64| {
        let values: Vec<u64> = turns.iter().map(of).collect();
        values
            .iter()
            .any(|count| *count > 0)
            .then(|| Series::counts(cx.text(name), hue, &values))
    };
    Plot {
        id: "turns",
        title: cx.text(Phrase::ManageTurnsEnded),
        note: None,
        shape: Shape::Bars,
        scale: Scale::Count,
        places: turns
            .iter()
            .map(|turn| {
                let short = if turn.later {
                    format!("{}+", turn.turn)
                } else {
                    turn.turn.to_string()
                };
                (
                    Phrase::ManageTurnNumber.fill(cx.lang, &[&short]),
                    short.clone(),
                )
            })
            .collect(),
        along: cx.text(Phrase::PictureTurn),
        series: [
            line(Phrase::BookWon, Hue::One, |turn| turn.won),
            line(Phrase::ManageGivenUp, Hue::Two, |turn| turn.given_up),
            line(Phrase::RankedDrawn, Hue::Three, |turn| turn.drawn),
            line(Phrase::ManageOtherEnd, Hue::Rest, |turn| turn.other),
        ]
        .into_iter()
        .flatten()
        .collect(),
        ..Plot::default()
    }
}

/// An AI's name: the house's level in words, a model as it calls itself.
fn ai_name(cx: &Cx<'_>, line: &crate::manage::ai_results::AiSums) -> String {
    let named = line.name.as_deref().map(|name| {
        crate::i18n::ai_name(cx.lang, name).map_or_else(|| name.to_owned(), str::to_owned)
    });
    named.unwrap_or_else(|| cx.text(Phrase::ManageNotRecorded))
}

pub(super) fn ai(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let Answered::AiResults(answer) = cx.at_gateway(Question::AiResults { days: cx.desk.days })?
    else {
        return Err(State::Loading);
    };
    let rows = answer
        .ais
        .iter()
        .enumerate()
        .map(|(at, line)| {
            let (now, was) = (line.now, line.before);
            let people = now.people.decided();
            let ais = now.ais.decided();
            let stood = Share {
                games: now.answers + now.stood_in,
                won: now.stood_in,
            };
            let name = ai_name(cx, line);
            Row::new(
                format!("{at} {name}"),
                vec![
                    Cell::text(name),
                    Cell::text(ai_kind(lang, line.kind)).meant(Tone::Quiet),
                    Cell::share(lang, people.share()),
                    points(cx, moved(Some(people), Some(was.people.decided()))),
                    Cell::count(lang, now.people.games),
                    Cell::share(lang, ais.share()),
                    Cell::count(lang, now.ais.games),
                    Cell::length(lang, now.median_secs),
                    now.median_turns.map_or_else(
                        || Cell::unknown(lang),
                        |turns| Cell::count(lang, u64::from(turns)),
                    ),
                    Cell::share(lang, stood.share()).meant(if now.stood_in > 0 {
                        Tone::Warn
                    } else {
                        Tone::Plain
                    }),
                ],
            )
        })
        .collect();
    let all = |of: fn(&crate::manage::ai_results::AiTallies) -> u64| {
        let sum = |before: bool| {
            answer
                .ais
                .iter()
                .map(|line| of(if before { &line.before } else { &line.now }))
                .sum()
        };
        crate::manage::sums::Compared {
            now: sum(false),
            before: sum(true),
        }
    };
    let mut page: Vec<Block> = cx.waiting(answer.waiting).into_iter().collect();
    page.push(Block::Tiles(vec![
        cx.compared(
            Phrase::ManageAgainstPeople,
            all(|t| t.people.games),
            Higher::Better,
        ),
        cx.compared(
            Phrase::ManageAmongAis,
            all(|t| t.ais.games),
            Higher::Neither,
        ),
        cx.compared(Phrase::ManageAnswers, all(|t| t.answers), Higher::Neither),
        cx.compared(
            Phrase::ManageStoodInAnswers,
            all(|t| t.stood_in),
            Higher::Worse,
        ),
    ]));
    page.push(Block::Table(Table {
        id: "ais",
        title: Some(cx.text(Phrase::ManageAis)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageSortName), 9.0).growing(1.6),
            Column::text(cx.text(Phrase::ManageKind), 6.0)
                .growing(0.6)
                .spare(6),
            Column::number(cx.text(Phrase::ManageWinsPeople), 8.0),
            Column::number(cx.text(Phrase::ManageChange), 6.5).spare(4),
            Column::number(cx.text(Phrase::ManageGames), 5.0),
            Column::number(cx.text(Phrase::ManageWinsAis), 8.0).spare(2),
            Column::number(cx.text(Phrase::ManageGames), 5.0).spare(3),
            Column::number(cx.text(Phrase::ManageMedianLength), 7.0).spare(5),
            Column::number(cx.text(Phrase::ManageMedianTurns), 6.0).spare(7),
            Column::number(cx.text(Phrase::ManageStoodInShare), 7.0).spare(1),
        ],
        rows,
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }));
    page.push(Block::Note(cx.text(Phrase::ManageAiNames), Tone::Quiet));
    Ok(page)
}
