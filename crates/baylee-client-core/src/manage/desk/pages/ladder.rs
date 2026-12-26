//! The ladder: how the Elo is spread and moves, how long people wait, and the
//! finished ranked games.

use super::super::wanted::{AtCentral, Seats, Wanted};
use super::super::{Answered, Detail};
use super::games::won_by;
use super::{
    Act, Block, Cell, Column, Control, Cx, Higher, Hue, Page, Phrase, Plot, Row, Scale, Series,
    Shape, State, Table, Tile, Tone, by_day, change, format, halves,
};
use crate::i18n::Lang;
use crate::manage::central::sums::{Ladder, LadderFormat, LadderSums, Spread};
use crate::manage::central::{Answer, Game, GamePlayer, GameResult, handle};
use crate::manage::say;
use crate::manage::sums::{Compared, change as moved};
use crate::ranks::api::League;

const FORMATS: [&str; 3] = ["standard", "highlander", "commander"];

pub(super) fn ladder(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let Answered::Central(answer) = cx.at_central(AtCentral::Ladder(cx.desk.days))? else {
        return Err(Block::State(State::Loading));
    };
    let Answer::Ladder { ladder } = &**answer else {
        return Err(Block::State(State::Loading));
    };
    let lang = cx.lang;
    // One format at a time: the ratings of two ladders have nothing in common.
    let chosen = cx
        .desk
        .filters
        .ladder
        .clone()
        .or_else(|| ladder.formats.first().map(|line| line.format.clone()))
        .unwrap_or_default();
    controls.push(
        cx.choice(
            None,
            ladder
                .formats
                .iter()
                .map(|line| {
                    (
                        format(lang, Some(&line.format)),
                        Act::Ladder(Some(line.format.clone())),
                        line.format == chosen,
                    )
                })
                .collect(),
        ),
    );
    let mut page = vec![Block::Tiles(tiles(cx, ladder))];
    if let Some(line) = ladder.formats.iter().find(|line| line.format == chosen) {
        page.push(halves(
            Block::Plot(spread(cx, line)),
            Block::Plot(means(cx, ladder, &chosen)),
        ));
        page.push(halves(
            Block::Plot(moves(cx, ladder, &chosen)),
            Block::Table(leagues(cx, &chosen)),
        ));
    }
    page.push(Block::Note(cx.text(Phrase::ManageLadderHow), Tone::Quiet));
    Ok(page)
}

fn points(value: i64) -> String {
    match value {
        0 => "±0".into(),
        1.. => format!("+{value}"),
        _ => format!("\u{2212}{}", value.unsigned_abs()),
    }
}

fn tiles(cx: &Cx<'_>, ladder: &Ladder) -> Vec<Tile> {
    let lang = cx.lang;
    let (now, was) = (&ladder.now, &ladder.before);
    let both = |of: fn(&LadderSums) -> u64| Compared {
        now: of(now),
        before: of(was),
    };
    let mut tiles = vec![
        cx.compared(
            Phrase::ManageMatchesPlayed,
            both(|sums| sums.matches),
            Higher::Better,
        ),
        Tile::new(
            cx.text(Phrase::ManageFilledShare),
            say::or_unknown(lang, now.filled_share(), say::percent),
        )
        .metered(now.filled_share())
        .noted(Phrase::ManageOfTotal.fill(lang, &[&cx.count(now.filled), &cx.count(now.matches)])),
    ];
    // No wait was kept before: then there is none to tell.
    if now.waits > 0 {
        let secs = |secs: Option<u32>| secs.map(u64::from);
        let before = (was.waits > 0)
            .then(|| secs(was.median_wait_secs))
            .flatten();
        let by = secs(now.median_wait_secs)
            .zip(before)
            .and_then(|(now, was)| moved(now, was));
        tiles.push(
            Tile {
                change: change(lang, by, Higher::Worse),
                ..cx.length(Phrase::ManageWait, secs(now.median_wait_secs), None)
            }
            .noted(Phrase::ManageNineOfTen.fill(
                lang,
                &[&say::or_unknown(
                    lang,
                    secs(now.p90_wait_secs),
                    say::duration,
                )],
            )),
        );
    }
    tiles.push(
        cx.compared(Phrase::ManageWentUp, both(|sums| sums.up), Higher::Neither)
            .noted(Phrase::ManageWentDown.fill(lang, &[&cx.count(now.down)])),
    );
    tiles.push(
        Tile::new(
            cx.text(Phrase::ManageMeanElo),
            now.people
                .mean
                .map_or_else(|| "–".to_owned(), |mean| mean.to_string()),
        )
        .noted(
            Phrase::ManageAiMean.fill(
                lang,
                &[&now
                    .ais
                    .mean
                    .map_or_else(|| "–".to_owned(), |mean| mean.to_string())],
            ),
        ),
    );
    tiles.push(
        Tile::new(
            cx.text(Phrase::ManagePointsGained),
            points(now.people.gained),
        )
        .noted(Phrase::ManagePointsHow.fill(lang, &[&points(now.ais.gained)])),
    );
    tiles
}

/// How many people and AI players stand in each hundred of Elo.
fn spread(cx: &Cx<'_>, line: &LadderFormat) -> Plot {
    let all = || line.people.steps.iter().chain(&line.ais.steps);
    let least = all().map(|step| step.from).min().unwrap_or(0);
    let most = all().map(|step| step.from).max().unwrap_or(0);
    let steps: Vec<i32> = (0..=(most - least) / 100)
        .map(|n| least + n * 100)
        .collect();
    // A step that is left out has nobody in it.
    let of = |spread: &Spread| -> Vec<u64> {
        steps
            .iter()
            .map(|from| {
                spread
                    .steps
                    .iter()
                    .find(|step| step.from == *from)
                    .map_or(0, |step| step.accounts)
            })
            .collect()
    };
    let middle = |spread: &Spread| {
        spread
            .median
            .map_or_else(|| "–".to_owned(), |median| median.to_string())
    };
    Plot {
        id: "spread",
        title: cx.text(Phrase::ManageSpread),
        note: Some(
            Phrase::ManageSpreadHow.fill(cx.lang, &[&middle(&line.people), &middle(&line.ais)]),
        ),
        shape: Shape::Bars,
        scale: Scale::Count,
        places: steps
            .iter()
            .map(|from| (format!("{from}–{}", from + 99), from.to_string()))
            .collect(),
        along: cx.text(Phrase::ManageElo),
        series: vec![
            Series::counts(
                cx.text(Phrase::RankedBoardPeople),
                Hue::One,
                &of(&line.people),
            ),
            Series::counts(
                cx.text(Phrase::ManageSectionAiPlayers),
                Hue::Two,
                &of(&line.ais),
            ),
        ],
        ..Plot::default()
    }
}

/// The days of the period, whether anything was played on them or not.
fn days(cx: &Cx<'_>) -> Vec<i64> {
    let today = cx.clock.today_utc();
    (today - i64::from(cx.desk.days) + 1..=today).collect()
}

/// The mean Elo of those who played on each day.
fn means(cx: &Cx<'_>, ladder: &Ladder, chosen: &str) -> Plot {
    let days = days(cx);
    let of = |ais: bool| -> Vec<Option<f64>> {
        days.iter()
            .map(|day| {
                let line = ladder
                    .days
                    .iter()
                    .find(|line| line.day == *day && line.format == chosen)?;
                let side = if ais { &line.ais } else { &line.people };
                side.mean.map(f64::from)
            })
            .collect()
    };
    Plot {
        shape: Shape::Lines,
        scale: Scale::Points,
        series: vec![
            Series {
                name: cx.text(Phrase::RankedBoardPeople),
                hue: Hue::One,
                values: of(false),
            },
            Series {
                name: cx.text(Phrase::ManageSectionAiPlayers),
                hue: Hue::Two,
                values: of(true),
            },
        ],
        ..by_day(
            cx,
            "means",
            Phrase::ManageMeans,
            cx.days_named(days.iter().copied()),
        )
    }
}

/// The points people gained together on each day. Above nothing, the ladder
/// rises.
fn moves(cx: &Cx<'_>, ladder: &Ladder, chosen: &str) -> Plot {
    let days = days(cx);
    let values = days
        .iter()
        .map(|day| {
            ladder
                .days
                .iter()
                .find(|line| line.day == *day && line.format == chosen)
                .map(|line| line.people.gained as f64)
        })
        .collect();
    Plot {
        shape: Shape::Beside,
        scale: Scale::Points,
        note: Some(cx.text(Phrase::ManageMovesHow)),
        series: vec![Series {
            name: cx.text(Phrase::RankedBoardPeople),
            hue: Hue::One,
            values,
        }],
        ..by_day(
            cx,
            "moves",
            Phrase::ManageMoves,
            cx.days_named(days.iter().copied()),
        )
    }
}

fn league(lang: Lang, key: &str) -> (usize, String) {
    let league: Option<League> = serde_json::from_value(serde_json::json!(key)).ok();
    match league {
        Some(league) => (
            league as usize,
            crate::ranks::league_name(league, lang).to_owned(),
        ),
        None => (usize::MAX, key.to_owned()),
    }
}

/// Who stands in which league now.
fn leagues(cx: &Cx<'_>, chosen: &str) -> Table {
    let lang = cx.lang;
    let days = cx.desk.days;
    let asked = if days * 2 <= 366 { days * 2 } else { days };
    let lines = match cx.know(&Wanted::Central(AtCentral::Statistics(asked))) {
        Some(Answered::Central(answer)) => match &**answer {
            Answer::Statistics { statistics } => statistics.leagues.as_slice(),
            _ => &[],
        },
        _ => &[],
    };
    let mut lines: Vec<_> = lines
        .iter()
        .filter(|line| line.format == chosen)
        .map(|line| (league(lang, &line.league), line))
        .collect();
    lines.sort_by_key(|line| std::cmp::Reverse(line.0.0));
    let people: u64 = lines.iter().map(|(_, line)| line.people).sum();
    let rows = lines
        .into_iter()
        .map(|((place, name), line)| {
            let share = (people > 0).then(|| line.people as f64 / people as f64);
            Row::new(
                line.league.clone(),
                vec![
                    Cell::ordered(name, place as f64),
                    Cell::count(lang, line.people),
                    Cell::share(lang, share),
                    Cell::count(lang, line.ai),
                ],
            )
        })
        .collect();
    Table {
        id: "leagues",
        title: Some(cx.text(Phrase::ManageLeagues)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageLeague), 8.0),
            Column::number(cx.text(Phrase::RankedBoardPeople), 5.5),
            Column::number(cx.text(Phrase::ManageShare), 6.0),
            Column::number(cx.text(Phrase::ManageSectionAiPlayers), 6.0).spare(1),
        ],
        rows,
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }
}

fn named(lang: Lang, player: &GamePlayer) -> String {
    handle(player.display_name.as_deref(), player.tag)
        .unwrap_or_else(|| Phrase::ManageUnnamed.text(lang).to_owned())
}

/// Who played, and what it did to their rating.
fn player(lang: Lang, player: &GamePlayer) -> String {
    let name = named(lang, player);
    match player.delta {
        Some(delta) => format!("{name} ({})", points(i64::from(delta))),
        None => name,
    }
}

/// A table of finished ranked games.
pub(super) fn games(cx: &Cx<'_>, id: &'static str, games: &[Game]) -> Table {
    let lang = cx.lang;
    let rows = games
        .iter()
        .map(|game| {
            let names: Vec<String> = game.players.iter().map(|line| player(lang, line)).collect();
            let how = match game.arranged.as_deref() {
                None => cx.text(Phrase::ManageTwoPeople),
                Some("fill_in") => cx.text(Phrase::ManageFilledIn),
                Some("carousel") => cx.text(Phrase::ManageCarousel),
                Some(other) => other.to_owned(),
            };
            Row::new(
                crate::manage::central::written(game.id),
                vec![
                    Cell::ordered(
                        cx.clock.moment(lang, game.finished_at),
                        game.finished_at as f64,
                    ),
                    Cell::text(format(lang, Some(&game.format))),
                    Cell::text(names.join(", ")),
                    won_by(
                        lang,
                        game.players
                            .iter()
                            .filter(|line| line.result == GameResult::Win)
                            .map(|line| named(lang, line)),
                    ),
                    Cell::text(how).meant(Tone::Quiet),
                    Cell::length(lang, Some(u64::from(game.seconds))),
                    Cell::text(game.origin.clone()).meant(Tone::Quiet),
                ],
            )
        })
        .collect();
    Table {
        id,
        about: 2,
        columns: vec![
            Column::text(cx.text(Phrase::ManageEndedAt), 7.0).growing(0.3),
            Column::text(cx.text(Phrase::CheckFormat), 6.5)
                .growing(0.4)
                .spare(2),
            Column::text(cx.text(Phrase::ManageTabPlayers), 14.0).growing(2.4),
            Column::text(cx.text(Phrase::ManageWinner), 7.0)
                .growing(0.5)
                .spare(4),
            Column::text(cx.text(Phrase::ManageArranged), 7.0)
                .growing(0.5)
                .spare(3),
            Column::number(cx.text(Phrase::ManageLength), 6.0).spare(1),
            Column::text(cx.text(Phrase::ManageOneGateway), 8.0)
                .growing(0.6)
                .spare(5),
        ],
        rows,
        per_page: 15,
        empty: Some(cx.text(Phrase::ManageNotFound)),
        ..Table::default()
    }
}

pub(super) fn matches(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    let filters = &cx.desk.filters;
    let mut formats = vec![(
        cx.text(Phrase::ManageAnyFormat),
        Act::Format(None),
        filters.format.is_none(),
    )];
    formats.extend(FORMATS.into_iter().map(|key| {
        (
            format(lang, Some(key)),
            Act::Format(Some(key.to_owned())),
            filters.format.as_deref() == Some(key),
        )
    }));
    controls.push(cx.choice(None, formats));
    let seats = [
        (Phrase::BrowseAll, Seats::Everyone),
        (Phrase::ManageTwoPeople, Seats::People),
        (Phrase::ManageFilledIn, Seats::Mixed),
        (Phrase::ManageCarousel, Seats::Ai),
    ]
    .into_iter()
    .map(|(name, seats)| (cx.text(name), Act::Seats(seats), filters.seats == seats))
    .collect();
    controls.push(cx.choice(None, seats));
    controls.push(cx.find(Phrase::ManageFindHere));
    // A filter of the other section's that the ladder has no format for.
    let format = filters
        .format
        .clone()
        .filter(|format| FORMATS.contains(&format.as_str()));
    let (found, more) = pages(cx, "matches", |before| AtCentral::Games {
        format: format.clone(),
        seats: filters.seats,
        before,
    })?;
    Ok(vec![Block::Table(Table {
        more,
        ..games(cx, "matches", &found)
    })])
}

/// The pages of ranked games a table wants, one after the other.
pub(super) fn pages(
    cx: &Cx<'_>,
    table: &str,
    ask: impl Fn(Option<[u8; 16]>) -> AtCentral,
) -> Result<(Vec<Game>, bool), Block> {
    let mut found: Vec<Game> = Vec::new();
    let mut before = None;
    for page in 0..=cx.further(table) {
        let wanted = Wanted::Central(ask(before));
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
        let Answer::Games { games, next } = &**answer else {
            break;
        };
        found.extend(games.iter().cloned());
        before = *next;
        if before.is_none() {
            break;
        }
    }
    Ok((found, before.is_some()))
}

/// The AI player or the person of a game's row, for the page of accounts.
pub(super) const fn account(id: [u8; 16]) -> Act {
    Act::Open(Detail::Account(id))
}
