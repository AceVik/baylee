//! How much is played, when, and how well it runs.

use super::super::moments::{week_here, weekday};
use super::super::{Answered, Question, Wanted};
use super::now::{games_by_day, players_by_day};
use super::{
    Block, Cell, Column, Cx, Higher, Hue, Page, Phrase, Plot, Row, Scale, Series, Shape, State,
    Table, Tile, Tone, by_day, change, halves, kind,
};
use crate::manage::connections::Losses;
use crate::manage::modes::Modes;
use crate::manage::say;
use crate::manage::statistics::{Ends, Statistics};
use crate::manage::sums::{Compared, Share};

pub(super) fn statistics(cx: &Cx<'_>) -> Page {
    let Answered::Statistics(sums) = cx.at_gateway(Question::Statistics { days: cx.desk.days })?
    else {
        return Err(Block::State(State::Loading));
    };
    let mut page = vec![
        Block::Tiles(tiles(cx, sums)),
        halves(
            Block::Plot(games_by_day(cx, &sums.daily)),
            Block::Plot(players_by_day(cx, &sums.daily)),
        ),
    ];
    if let Some(Answered::Modes(modes)) =
        cx.know(&Wanted::Gateway(Question::Modes { days: cx.desk.days }))
    {
        page.push(Block::Table(modes_table(cx, modes)));
    } else {
        page.push(Block::Table(lengths(cx, sums)));
    }
    page.push(halves(
        Block::Table(ends(cx, sums)),
        Block::Table(against(cx, sums)),
    ));
    page.push(halves(
        Block::Table(formats(cx, sums)),
        Block::Table(
            cx.ranking(
                "colours",
                Phrase::ManageColours,
                Phrase::ManageColour,
                Phrase::RoomDecks,
                sums.colours
                    .iter()
                    .map(|line| (super::colours(cx.lang, &line.colours), line.decks)),
            ),
        ),
    ));
    page.push(Block::Table(
        cx.ranking(
            "commanders",
            Phrase::ManageCommanders,
            Phrase::FormatCommander,
            Phrase::RoomDecks,
            sums.commanders
                .iter()
                .map(|line| (line.name.clone(), line.decks)),
        ),
    ));
    if sums.listed_from > 1 {
        page.push(Block::Note(
            Phrase::ManageListedFrom.fill(cx.lang, &[&sums.listed_from.to_string()]),
            Tone::Quiet,
        ));
    }
    page.extend(cx.since(Phrase::ManageKindsSince, sums.kinds_since.as_deref()));
    Ok(page)
}

fn begun(sums: &Statistics) -> u64 {
    sums.daily
        .kinds
        .iter()
        .flat_map(|kind| kind.games.iter())
        .sum()
}

fn tiles(cx: &Cx<'_>, sums: &Statistics) -> Vec<Tile> {
    let lang = cx.lang;
    let before = sums.before.as_ref();
    let against = |now: u64, was: Option<u64>, higher: Higher| {
        change(
            lang,
            was.and_then(|was| crate::manage::sums::change(now, was)),
            higher,
        )
    };
    let games = begun(sums);
    let days = u64::from(sums.days.max(1));
    let void = sums.ends.void();
    let void_share = Share {
        games: sums.ends.all(),
        won: void,
    }
    .share();
    vec![
        Tile::new(cx.text(Phrase::ManageGames), cx.count(games))
            .against(against(
                games,
                before.map(|b| b.kinds.iter().map(|kind| kind.games).sum()),
                Higher::Better,
            ))
            .noted(
                Phrase::ManageADay.fill(lang, &[&say::number(lang, games as f64 / days as f64)]),
            ),
        Tile::new(cx.text(Phrase::ManageTabPlayers), cx.count(sums.players))
            .against(against(
                sums.players,
                before.map(|b| b.players),
                Higher::Better,
            ))
            .noted(cx.text(Phrase::ManageWithoutRanked)),
        cx.length(
            Phrase::ManageMedianLength,
            sums.lengths.median_secs,
            before.and_then(|b| b.lengths.median_secs),
        )
        .noted(Phrase::ManageNineOfTen.fill(
            lang,
            &[&say::or_unknown(lang, sums.lengths.p90_secs, say::duration)],
        )),
        Tile::new(
            cx.text(Phrase::ManageMedianTurns),
            sums.lengths
                .median_turns
                .map_or_else(|| "–".to_owned(), |turns| turns.to_string()),
        )
        .against(change(
            lang,
            sums.lengths
                .median_turns
                .zip(before.and_then(|b| b.lengths.median_turns))
                .and_then(|(now, was)| crate::manage::sums::change(u64::from(now), u64::from(was))),
            Higher::Neither,
        ))
        .noted(
            Phrase::ManageNineOfTen.fill(
                lang,
                &[&sums
                    .lengths
                    .p90_turns
                    .map_or_else(|| "–".to_owned(), |turns| turns.to_string())],
            ),
        ),
        Tile::new(cx.text(Phrase::ManageWithoutResult), cx.count(void))
            .against(against(void, before.map(|b| b.ends.void()), Higher::Worse))
            .noted(say::or_unknown(lang, void_share, say::percent)),
    ]
}

/// The ends in the order they are shown, with whether each is one to look at.
fn each_end(ends: &Ends) -> Vec<(Phrase, u64, Tone)> {
    let mut list = vec![
        (Phrase::BookWon, ends.won, Tone::Plain),
        (Phrase::RankedDrawn, ends.drawn, Tone::Plain),
    ];
    // An engine that does not say so has those games among the won ones.
    if let Some(given_up) = ends.given_up {
        list.push((Phrase::ManageGivenUp, given_up, Tone::Plain));
    }
    list.extend([
        (Phrase::ManageAbandoned, ends.abandoned, Tone::Plain),
        (Phrase::ManageEndClosed, ends.closed, Tone::Warn),
        (Phrase::ManageCutOff, ends.cut_off, Tone::Bad),
        (Phrase::ManageOtherEnd, ends.other, Tone::Plain),
    ]);
    list
}

/// A table of a few names, each with its number, its share and its change.
fn compared(
    cx: &Cx<'_>,
    id: &'static str,
    title: Phrase,
    name: Phrase,
    lines: Vec<(String, u64, Option<u64>, Tone)>,
) -> Table {
    let lang = cx.lang;
    let all: u64 = lines.iter().map(|line| line.1).sum();
    let compared = lines.iter().any(|line| line.2.is_some());
    let rows = lines
        .into_iter()
        .map(|(name, now, before, tone)| {
            let share = Share {
                games: all,
                won: now,
            };
            let mut cells = vec![
                Cell::text(name.clone()).meant(if now > 0 { tone } else { Tone::Plain }),
                Cell::count(lang, now),
                Cell::share(lang, share.share()),
            ];
            if compared {
                cells.push(Cell::change(
                    lang,
                    before.and_then(|before| crate::manage::sums::change(now, before)),
                    Higher::Neither,
                ));
            }
            Row::new(name, cells)
        })
        .collect();
    let mut columns = vec![
        Column::text(cx.text(name), 9.0),
        Column::number(cx.text(Phrase::ManageGames), 5.0),
        Column::number(cx.text(Phrase::ManageShare), 6.0),
    ];
    if compared {
        columns.push(Column::number(cx.text(Phrase::ManageChange), 6.0).spare(1));
    }
    Table {
        id,
        title: Some(cx.text(title)),
        columns,
        rows,
        per_page: 10,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }
}

fn ends(cx: &Cx<'_>, sums: &Statistics) -> Table {
    let before = sums.before.as_ref().map(|before| each_end(&before.ends));
    let lines = each_end(&sums.ends)
        .into_iter()
        .map(|(name, now, tone)| {
            let was = before
                .as_ref()
                .and_then(|before| before.iter().find(|line| line.0 == name))
                .map(|line| line.1);
            (cx.text(name), now, was, tone)
        })
        .collect();
    compared(cx, "ends", Phrase::ManageEnds, Phrase::ManageEndHow, lines)
}

fn against(cx: &Cx<'_>, sums: &Statistics) -> Table {
    let was = sums.before.as_ref().map(|before| &before.against);
    let now = &sums.against;
    let line = |name: Phrase, now: u64, was: Option<u64>| (cx.text(name), now, was, Tone::Plain);
    let mut lines = vec![
        line(Phrase::RankedBoardPeople, now.people, was.map(|w| w.people)),
        line(Phrase::ManageAiHouse, now.house, was.map(|w| w.house)),
        line(Phrase::ManageAiModel, now.models, was.map(|w| w.models)),
        line(Phrase::ManageAlone, now.nobody, was.map(|w| w.nobody)),
    ];
    if now.unknown > 0 {
        lines.push(line(
            Phrase::ManageNotRecorded,
            now.unknown,
            was.map(|w| w.unknown),
        ));
    }
    compared(
        cx,
        "against",
        Phrase::ManageAgainst,
        Phrase::ManageOpponent,
        lines,
    )
}

fn formats(cx: &Cx<'_>, sums: &Statistics) -> Table {
    let mut lines: Vec<(String, u64)> = sums
        .daily
        .formats
        .iter()
        .map(|days| {
            (
                super::format(cx.lang, days.format.as_deref()),
                days.games.iter().sum(),
            )
        })
        .filter(|(_, games)| *games > 0)
        .collect();
    lines.sort_by_key(|line| std::cmp::Reverse(line.1));
    cx.ranking(
        "formats",
        Phrase::ManageFormats,
        Phrase::CheckFormat,
        Phrase::ManageGames,
        lines.into_iter(),
    )
}

fn lengths(cx: &Cx<'_>, sums: &Statistics) -> Table {
    let lang = cx.lang;
    let turns = |turns: Option<u32>| {
        turns.map_or_else(
            || Cell::unknown(lang),
            |turns| Cell::count(lang, u64::from(turns)),
        )
    };
    let rows = sums
        .kinds
        .iter()
        .map(|line| {
            Row::new(
                line.kind.key(),
                vec![
                    Cell::text(kind(lang, line.kind)),
                    Cell::count(lang, line.lengths.games),
                    Cell::length(lang, line.lengths.median_secs),
                    Cell::length(lang, line.lengths.p90_secs),
                    turns(line.lengths.median_turns),
                    turns(line.lengths.p90_turns),
                ],
            )
        })
        .collect();
    Table {
        id: "lengths",
        title: Some(cx.text(Phrase::ManageLengths)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageKind), 8.0),
            Column::number(cx.text(Phrase::ManageGames), 5.0),
            Column::number(cx.text(Phrase::ManageMedianLength), 7.0),
            Column::number(cx.text(Phrase::ManageNineOfTenLength), 7.0).spare(2),
            Column::number(cx.text(Phrase::ManageMedianTurns), 6.0),
            Column::number(cx.text(Phrase::ManageNineOfTenTurns), 6.0).spare(1),
        ],
        rows,
        per_page: 10,
        ..Table::default()
    }
}

/// Each kind of game: begun, how it went for the people in it, how long.
fn modes_table(cx: &Cx<'_>, modes: &Modes) -> Table {
    let lang = cx.lang;
    let rows = modes
        .modes
        .iter()
        .map(|mode| {
            let (now, was) = (mode.now, mode.before);
            let share = |part: u64| {
                Cell::share(
                    lang,
                    Share {
                        games: now.begun,
                        won: part,
                    }
                    .share(),
                )
            };
            Row::new(
                mode.kind.key(),
                vec![
                    Cell::text(kind(lang, mode.kind)),
                    Cell::count(lang, now.begun),
                    Cell::change(
                        lang,
                        crate::manage::sums::change(now.begun, was.begun),
                        Higher::Better,
                    ),
                    share(now.won),
                    share(now.lost),
                    Cell::count(lang, now.given_up),
                    Cell::count(lang, now.abandoned),
                    Cell::count(lang, now.void).meant(if now.void > 0 {
                        Tone::Warn
                    } else {
                        Tone::Plain
                    }),
                    Cell::length(lang, now.median_secs),
                ],
            )
        })
        .collect();
    Table {
        id: "modes",
        title: Some(cx.text(Phrase::ManageModes)),
        note: Some(cx.text(Phrase::ManageModesHow)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageKind), 8.0),
            Column::number(cx.text(Phrase::ManageBegun), 5.5),
            Column::number(cx.text(Phrase::ManageChange), 5.5).spare(2),
            Column::number(cx.text(Phrase::ManagePeopleWon), 7.0),
            Column::number(cx.text(Phrase::ManagePeopleLost), 7.0).spare(3),
            Column::number(cx.text(Phrase::ManageGivenUp), 6.5).spare(4),
            Column::number(cx.text(Phrase::ManageAbandoned), 6.5).spare(5),
            Column::number(cx.text(Phrase::ManageWithoutResult), 6.5).spare(6),
            Column::number(cx.text(Phrase::ManageMedianLength), 7.0).spare(1),
        ],
        rows,
        per_page: 10,
        ..Table::default()
    }
}

pub(super) fn hours(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let Answered::People(people) = cx.at_gateway(Question::People { days: cx.desk.days })? else {
        return Err(Block::State(State::Loading));
    };
    let mut tiles = vec![
        cx.compared(Phrase::ManageTabPlayers, people.players, Higher::Better)
            .noted(cx.text(Phrase::ManageWithoutRanked)),
        cx.compared(Phrase::ManageNewcomers, people.newcomers, Higher::Better),
        cx.compared(Phrase::ManageGuests, people.guests, Higher::Neither),
    ];
    if let Some(back) = people.back {
        // Nothing is said of a period in which it was not counted yet.
        tiles.push(cx.compared(Phrase::ManageCameBack, back, Higher::Better));
    }
    let away = |count: u64| Share {
        games: people.accounts,
        won: count,
    };
    for (label, count) in [
        (Phrase::ManageAwayTwoWeeks, people.away_14),
        (Phrase::ManageAwayMonth, people.away_30),
    ] {
        tiles.push(
            Tile::new(cx.text(label), cx.count(count))
                .metered(away(count).share())
                .noted(
                    Phrase::ManageOfTotal
                        .fill(lang, &[&cx.count(count), &cx.count(people.accounts)]),
                ),
        );
    }
    let here = week_here(&people.hours, cx.clock.offset);
    let week = Plot {
        id: "week",
        title: cx.text(Phrase::ManageWeek),
        note: Some(cx.text(Phrase::ManageWeekHow)),
        shape: Shape::Field,
        scale: Scale::Count,
        places: (0..24)
            .map(|hour| {
                (
                    format!("{hour:02}:00–{:02}:00", (hour + 1) % 24),
                    format!("{hour:02}"),
                )
            })
            .collect(),
        along: cx.text(Phrase::ManageHour),
        series: here
            .iter()
            .enumerate()
            .map(|(day, games)| Series::counts(weekday(lang, day), Hue::One, games))
            .collect(),
        opens: Vec::new(),
        as_table: false,
    };
    let mut page = vec![Block::Tiles(tiles), Block::Plot(week)];
    let days = |rows: &[Vec<u64>]| -> Vec<u64> {
        week_here(rows, cx.clock.offset)
            .iter()
            .map(|row| row.iter().sum())
            .collect()
    };
    let (now, before) = (days(&people.hours), days(&people.hours_before));
    page.push(Block::Plot(Plot {
        shape: Shape::Beside,
        places: (0..7)
            .map(|day| {
                let name = weekday(lang, day).to_owned();
                (name.clone(), name)
            })
            .collect(),
        along: cx.text(Phrase::ManageWeekday),
        series: vec![
            Series::counts(cx.text(Phrase::ManageThisPeriod), Hue::One, &now),
            Series::counts(cx.text(Phrase::ManagePeriodBefore), Hue::Rest, &before),
        ],
        ..by_day(cx, "weekdays", Phrase::ManageWeekdays, Vec::new())
    }));
    page.extend(cx.since(Phrase::ManageBackSince, people.back_since.as_deref()));
    if people.away_unknown > 0 {
        page.push(Block::Note(
            Phrase::ManageAwayUnknown.fill(lang, &[&cx.count(people.away_unknown)]),
            Tone::Quiet,
        ));
    }
    Ok(page)
}

pub(super) fn connections(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let Answered::Connections(answer) =
        cx.at_gateway(Question::Connections { days: cx.desk.days })?
    else {
        return Err(Block::State(State::Loading));
    };
    let (now, was) = (answer.now, answer.before);
    let both = |of: fn(&Losses) -> u64| Compared {
        now: of(&now),
        before: of(&was),
    };
    let share = |part: u64, all: u64| {
        let share = Share {
            games: all,
            won: part,
        };
        say::or_unknown(lang, share.share(), say::percent)
    };
    let mut tiles = vec![
        cx.compared(Phrase::ManageLost, both(|l| l.lost), Higher::Worse)
            .noted(Phrase::ManageInGames.fill(
                lang,
                &[
                    &cx.count(now.games_with_a_loss),
                    &share(now.games_with_a_loss, now.games),
                ],
            )),
        cx.compared(Phrase::ManageBackInTime, both(|l| l.back), Higher::Neither)
            .noted(share(now.back, now.lost)),
        cx.compared(Phrase::ManageStoodIn, both(|l| l.stood_in), Higher::Worse)
            .noted(share(now.stood_in, now.lost)),
        cx.compared(
            Phrase::ManageGamesLost,
            both(|l| l.games_lost),
            Higher::Worse,
        ),
        cx.compared(Phrase::ManageClocks, both(|l| l.clocks), Higher::Worse)
            .noted(Phrase::ManageInGames.fill(
                lang,
                &[
                    &cx.count(now.games_with_a_clock),
                    &share(now.games_with_a_clock, now.games),
                ],
            )),
    ];
    if answer.answers_since.is_some() {
        let ms = |ms: Option<u32>| say::or_unknown(lang, ms.map(f64::from), say::millis);
        let by = now
            .answers
            .median_ms
            .zip(was.answers.median_ms)
            .and_then(|(now, was)| crate::manage::sums::change(u64::from(now), u64::from(was)));
        tiles.push(
            Tile::new(cx.text(Phrase::ManageAnswer), ms(now.answers.median_ms))
                .against(change(lang, by, Higher::Worse))
                .noted(Phrase::ManageNineteenOfTwenty.fill(lang, &[&ms(now.answers.p95_ms)])),
        );
    }
    let mut page: Vec<Block> = cx.waiting(answer.waiting).into_iter().collect();
    page.push(Block::Tiles(tiles));
    if answer.answers_since.is_some() {
        page.push(Block::Plot(answers_by_hour(cx, answer)));
    }
    page.push(Block::Note(
        Phrase::ManageOfGames.fill(lang, &[&cx.count(now.games)]),
        Tone::Quiet,
    ));
    page.extend(cx.since(Phrase::ManageAnswersSince, answer.answers_since.as_deref()));
    Ok(page)
}

/// How fast the games answered at each hour of the reader's day.
fn answers_by_hour(cx: &Cx<'_>, answer: &crate::manage::connections::Connections) -> Plot {
    let by = (f64::from(cx.clock.offset) / 3600.0).round() as i64;
    let at = |hour: usize| {
        answer
            .hours
            .get((hour as i64 - by).rem_euclid(24) as usize)
            .copied()
            .unwrap_or_default()
    };
    let line = |of: fn(&crate::manage::connections::Answers) -> Option<u32>| {
        (0..24).map(|hour| of(&at(hour)).map(f64::from)).collect()
    };
    Plot {
        id: "answers",
        title: cx.text(Phrase::ManageAnswersByHour),
        note: None,
        shape: Shape::Lines,
        scale: Scale::Millis,
        places: (0..24)
            .map(|hour| {
                (
                    format!("{hour:02}:00–{:02}:00", (hour + 1) % 24),
                    format!("{hour:02}"),
                )
            })
            .collect(),
        along: cx.text(Phrase::ManageHour),
        series: vec![
            Series {
                name: cx.text(Phrase::ManageMiddle),
                hue: Hue::Three,
                values: line(|answers| answers.median_ms),
            },
            Series {
                name: cx.text(Phrase::ManageSlowTwentieth),
                hue: Hue::Two,
                values: line(|answers| answers.p95_ms),
            },
        ],
        opens: Vec::new(),
        as_table: false,
    }
}
