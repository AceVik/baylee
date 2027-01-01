//! Baylee Central in sums, its tasks, its chat, its gateways and its audit.

use super::super::Answered;
use super::super::central_orders::AtCentral as Order;
use super::super::orders::Intent;
use super::super::wanted::{AtCentral, Wanted};
use super::{
    Act, Block, Cell, Column, Control, Cx, Higher, Hue, Page, Phrase, Plot, Row, Scale, Series,
    Shape, State, Table, Tile, Tone, by_day, change, danger, format, format_hue, halves,
};
use crate::i18n::Lang;
use crate::manage::central::sums::{Challenges, Runs, Tries};
use crate::manage::central::{Answer, Approval, Overview, Statistics, Who, handle};
use crate::manage::say;
use crate::manage::sums::{Share, change as moved};

/// The most days Central counts at once.
const MOST_DAYS: u16 = 366;

fn answer<'a>(cx: &Cx<'a>, asked: AtCentral) -> Result<&'a Answer, State> {
    match cx.at_central(asked)? {
        Answered::Central(answer) => Ok(answer),
        _ => Err(State::Loading),
    }
}

/// The two periods of Central's statistics: this one's first day, and the
/// answer over both of them.
struct Periods<'a> {
    sums: &'a Statistics,
    /// The first day of this period.
    from: i64,
    /// Whether the days before it are all there.
    both: bool,
}

fn periods<'a>(cx: &Cx<'a>) -> Result<Periods<'a>, State> {
    let days = cx.desk.days;
    // Its answer has no period before: twice the days are asked for and split.
    let both = days * 2 <= MOST_DAYS;
    let asked = if both { days * 2 } else { days };
    let Answer::Statistics { statistics } = answer(cx, AtCentral::Statistics(asked))? else {
        return Err(State::Loading);
    };
    Ok(Periods {
        sums: statistics,
        from: statistics.first_day + if both { i64::from(days) } else { 0 },
        both,
    })
}

impl Periods<'_> {
    /// A sum over the days of this period, and over those before it.
    fn sum(&self, of: impl Iterator<Item = (i64, u64)>) -> (u64, Option<u64>) {
        let (mut now, mut before) = (0, 0);
        for (day, count) in of {
            if day >= self.from {
                now += count;
            } else {
                before += count;
            }
        }
        (now, self.both.then_some(before))
    }

    /// The days of this period.
    fn days(&self, cx: &Cx<'_>) -> Vec<i64> {
        (self.from..self.from + i64::from(cx.desk.days)).collect()
    }
}

fn counted(cx: &Cx<'_>, label: Phrase, (now, before): (u64, Option<u64>), higher: Higher) -> Tile {
    Tile::new(cx.text(label), cx.count(now)).against(change(
        cx.lang,
        before.and_then(|before| moved(now, before)),
        higher,
    ))
}

pub(super) fn central(cx: &Cx<'_>) -> Page {
    let Answer::Overview { overview } = answer(cx, AtCentral::Overview)? else {
        return Err(State::Loading);
    };
    let periods = periods(cx);
    let mut page = vec![Block::Tiles(tiles(cx, overview, periods.as_ref().ok()))];
    match periods {
        Ok(periods) => page.extend(sums(cx, &periods)),
        Err(instead) => page.push(Block::State(instead)),
    }
    match countries(cx) {
        Ok(blocks) => page.extend(blocks),
        Err(instead) => page.push(Block::State(instead)),
    }
    Ok(page)
}

fn tiles(cx: &Cx<'_>, overview: &Overview, periods: Option<&Periods<'_>>) -> Vec<Tile> {
    let lang = cx.lang;
    let mut tiles = vec![
        Tile::new(cx.text(Phrase::ManageAccounts), cx.count(overview.accounts))
            .noted(Phrase::ManageInSevenDays.fill(lang, &[&cx.count(overview.accounts_week)])),
        Tile::new(
            cx.text(Phrase::ManageTabGateways),
            Phrase::ManageOfTotal.fill(
                lang,
                &[
                    &cx.count(overview.gateways_online),
                    &cx.count(overview.gateways_approved),
                ],
            ),
        )
        .noted(cx.text(Phrase::ManageOnline)),
        Tile::new(
            cx.text(Phrase::ManagePending),
            cx.count(overview.gateways_pending),
        )
        .meant(if overview.gateways_pending > 0 {
            Tone::Warn
        } else {
            Tone::Plain
        }),
    ];
    if let Some(periods) = periods {
        let sums = periods.sums;
        let games = periods.sum(sums.games.iter().map(|day| (day.day, day.finished)));
        let filled = periods.sum(sums.games.iter().map(|day| (day.day, day.fill_in)));
        let carousel = periods.sum(sums.games.iter().map(|day| (day.day, day.carousel)));
        tiles.push(counted(
            cx,
            Phrase::ManageNewAccounts,
            periods.sum(sums.new_accounts.iter().map(|day| (day.day, day.count))),
            Higher::Better,
        ));
        tiles.push(
            counted(cx, Phrase::ManageRankedGames, games, Higher::Better)
                .noted(Phrase::ManageAmongAisCount.fill(lang, &[&cx.count(carousel.0)])),
        );
        let share = |part: u64, all: u64| {
            Share {
                games: all,
                won: part,
            }
            .share()
        };
        let people = games.0.saturating_sub(carousel.0);
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageFilledShare),
                say::or_unknown(lang, share(filled.0, people), say::percent),
            )
            .metered(share(filled.0, people))
            .noted(Phrase::ManageOfTotal.fill(lang, &[&cx.count(filled.0), &cx.count(people)])),
        );
    }
    tiles
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
fn sums(cx: &Cx<'_>, periods: &Periods<'_>) -> Vec<Block> {
    let lang = cx.lang;
    let sums = periods.sums;
    let days = periods.days(cx);
    let on = |day: i64| usize::try_from(day - periods.from).ok();
    let mut new = vec![0; days.len()];
    for day in &sums.new_accounts {
        if let Some(count) = on(day.day).and_then(|at| new.get_mut(at)) {
            *count += day.count;
        }
    }
    let mut formats: Vec<&str> = Vec::new();
    for day in &sums.games {
        if !formats.contains(&day.format.as_str()) {
            formats.push(&day.format);
        }
    }
    let games = formats
        .iter()
        .map(|key| {
            let mut counts = vec![0; days.len()];
            for day in sums.games.iter().filter(|day| day.format == *key) {
                if let Some(count) = on(day.day).and_then(|at| counts.get_mut(at)) {
                    *count += day.finished;
                }
            }
            Series::counts(format(lang, Some(key)), format_hue(key), &counts)
        })
        .collect();
    // A day nobody counted is a gap: the activity is kept day by day.
    let active = |of: fn(&crate::manage::central::ActivityDay) -> u64| {
        days.iter()
            .map(|day| {
                sums.activity
                    .iter()
                    .find(|line| line.day == *day)
                    .map(|line| of(line) as f64)
            })
            .collect::<Vec<_>>()
    };
    let names = cx.days_named(days.iter().copied());
    let mut blocks = vec![
        halves(
            Block::Plot(Plot {
                series: games,
                ..by_day(
                    cx,
                    "ranked-by-day",
                    Phrase::ManageRankedGames,
                    names.clone(),
                )
            }),
            Block::Plot(Plot {
                series: vec![Series::counts(
                    cx.text(Phrase::ManageNewAccounts),
                    Hue::One,
                    &new,
                )],
                ..by_day(
                    cx,
                    "accounts-by-day",
                    Phrase::ManageNewAccounts,
                    names.clone(),
                )
            }),
        ),
        halves(
            Block::Plot(Plot {
                shape: Shape::Lines,
                series: vec![
                    Series {
                        name: cx.text(Phrase::ManageOnTheDay),
                        hue: Hue::One,
                        values: active(|day| day.daily),
                    },
                    Series {
                        name: cx.text(Phrase::ManageOnTheWeek),
                        hue: Hue::Two,
                        values: active(|day| day.weekly),
                    },
                ],
                ..by_day(cx, "activity", Phrase::ManageActive, names)
            }),
            Block::Plot(retention(cx, sums)),
        ),
    ];
    let hosts = cx.ranking(
        "hosts",
        Phrase::ManageHostedBy,
        Phrase::ManageOneGateway,
        Phrase::ManageGames,
        sums.hosts
            .iter()
            .map(|host| (host.origin.clone(), host.games)),
    );
    let durations = Table {
        id: "durations",
        title: Some(cx.text(Phrase::ManageLengths)),
        columns: vec![
            Column::text(cx.text(Phrase::CheckFormat), 8.0),
            Column::number(cx.text(Phrase::ManageGames), 5.0),
            Column::number(cx.text(Phrase::ManageMedianLength), 7.0),
            Column::number(cx.text(Phrase::ManageNineOfTenLength), 7.0).spare(1),
        ],
        rows: sums
            .durations
            .iter()
            .map(|line| {
                Row::new(
                    line.format.clone(),
                    vec![
                        Cell::text(format(lang, Some(&line.format))),
                        Cell::count(lang, line.games),
                        Cell::length(lang, Some(u64::from(line.median))),
                        Cell::length(lang, Some(u64::from(line.p90))),
                    ],
                )
            })
            .collect(),
        per_page: 8,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    };
    blocks.push(halves(Block::Table(durations), Block::Table(hosts)));
    blocks
}

/// Of the accounts made in each week, how many were back in the weeks after.
fn retention(cx: &Cx<'_>, sums: &Statistics) -> Plot {
    let weeks = sums
        .retention
        .iter()
        .map(|cell| (cell.week - cell.cohort) / 7)
        .max()
        .unwrap_or(0);
    let mut cohorts: Vec<_> = sums.cohorts.clone();
    cohorts.sort_by_key(|cohort| cohort.day);
    let series = cohorts
        .iter()
        .map(|cohort| Series {
            name: cx.clock.day(cx.lang, cohort.day),
            hue: Hue::One,
            values: (0..=weeks)
                .map(|week| {
                    let cell = sums.retention.iter().find(|cell| {
                        cell.cohort == cohort.day && (cell.week - cell.cohort) / 7 == week
                    })?;
                    (cohort.count > 0).then_some(cell.accounts as f64 / cohort.count as f64)
                })
                .collect(),
        })
        .collect();
    Plot {
        id: "retention",
        title: cx.text(Phrase::ManageRetention),
        note: Some(cx.text(Phrase::ManageRetentionHow)),
        shape: Shape::Field,
        scale: Scale::Share,
        places: (0..=weeks)
            .map(|week| {
                (
                    Phrase::ManageWeekNumber.fill(cx.lang, &[&week.to_string()]),
                    week.to_string(),
                )
            })
            .collect(),
        along: cx.text(Phrase::ManageWeeksAfter),
        series,
        ..Plot::default()
    }
}

/// Where people sign in from. The licence of its source asks for its name and
/// its address beside it.
pub(super) fn countries(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let Answer::Countries { counts } = answer(cx, AtCentral::Countries)? else {
        return Err(State::Loading);
    };
    let mut lines: Vec<(i64, &str)> = Vec::new();
    for count in counts {
        let line = (count.month, count.country.as_str());
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    let cell = |month: i64, country: &str, event: &str| {
        let found = counts
            .iter()
            .find(|count| count.month == month && count.country == country && count.event == event);
        match found.map(|count| count.count) {
            None => Cell::unknown(lang),
            Some(None) => {
                Cell::ordered(cx.text(Phrase::ManageFewerThanFive), 0.5).meant(Tone::Quiet)
            }
            Some(Some(count)) => Cell::count(lang, u64::from(count)),
        }
    };
    let rows = lines
        .into_iter()
        .map(|(month, country)| {
            let name = if country == "ZZ" {
                cx.text(Phrase::ManageNotRecorded)
            } else {
                country.to_owned()
            };
            Row::new(
                format!("{month} {country}"),
                vec![
                    Cell::ordered(month_name(cx, month), month as f64),
                    Cell::text(name),
                    cell(month, country, "sign_in"),
                    cell(month, country, "registration"),
                ],
            )
        })
        .collect();
    let (words, link) = central_api::admin::countries::ATTRIBUTION;
    Ok(vec![
        Block::Table(Table {
            id: "countries",
            title: Some(cx.text(Phrase::ManageCountries)),
            columns: vec![
                Column::text(cx.text(Phrase::ManageMonth), 7.0),
                Column::text(cx.text(Phrase::ManageCountry), 7.0),
                Column::number(cx.text(Phrase::ManageSignIns), 7.0),
                Column::number(cx.text(Phrase::ManageRegistrations), 7.0),
            ],
            rows,
            per_page: 8,
            empty: Some(cx.text(Phrase::ManageNothingYet)),
            ..Table::default()
        }),
        Block::Controls(vec![Control::press(words, Act::Link(link))]),
    ])
}

/// A month with its year.
fn month_name(cx: &Cx<'_>, first: i64) -> String {
    let day = cx.clock.day(cx.lang, first);
    // The first of a month: the month is what is meant.
    super::super::moments::written_day(first).map_or(day, |day| {
        let month = day.get(5..7).and_then(|m| m.parse::<u8>().ok());
        let month = month.and_then(|month| time::Month::try_from(month).ok());
        match month {
            Some(month) => format!("{} {}", cx.lang.month_name(month), &day[..4]),
            None => day,
        }
    })
}

fn tries_cells(lang: Lang, tries: &Tries) -> Vec<Cell> {
    let over = tries.won + tries.lost + tries.given_up;
    let won = Share {
        games: over,
        won: tries.won,
    };
    vec![
        Cell::count(lang, tries.begun),
        Cell::count(lang, tries.players),
        Cell::share(lang, won.share()),
        Cell::count(lang, tries.given_up),
        tries.median_turn.map_or_else(
            || Cell::unknown(lang),
            |turn| Cell::count(lang, u64::from(turn)),
        ),
    ]
}

fn tries_columns(cx: &Cx<'_>) -> Vec<Column> {
    vec![
        Column::number(cx.text(Phrase::ManageBegun), 5.5),
        Column::number(cx.text(Phrase::ManageTabPlayers), 5.5).spare(1),
        Column::number(cx.text(Phrase::ManageWonShare), 7.0),
        Column::number(cx.text(Phrase::ManageGivenUp), 6.5).spare(2),
        Column::number(cx.text(Phrase::ManageWonOnTurn), 7.0).spare(3),
    ]
}

pub(super) fn task_kind(cx: &Cx<'_>, kind: &str) -> String {
    match kind {
        "daily" => cx.text(Phrase::ChallengeDaily),
        "weekly" => cx.text(Phrase::ChallengeWeekly),
        "tower" => cx.text(Phrase::ManageKindTower),
        other => other.to_owned(),
    }
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
pub(super) fn challenges(cx: &Cx<'_>) -> Page {
    let Answer::Challenges { challenges } = answer(cx, AtCentral::Challenges(cx.desk.days))? else {
        return Err(State::Loading);
    };
    let lang = cx.lang;
    let Challenges {
        kinds,
        tasks,
        tower,
    } = &**challenges;
    let mut tiles = Vec::new();
    for kind in kinds {
        let (now, was) = (&kind.now, &kind.before);
        let won = |tries: &Tries| {
            Share {
                games: tries.won + tries.lost + tries.given_up,
                won: tries.won,
            }
            .share()
        };
        tiles.push(
            Tile::new(task_kind(cx, &kind.kind), cx.count(now.begun))
                .against(change(lang, moved(now.begun, was.begun), Higher::Better))
                .noted(format!(
                    "{} · {}",
                    Phrase::ManagePlayersCount.fill(lang, &[&cx.count(now.players)]),
                    Phrase::ManageWonOf
                        .fill(lang, &[&say::or_unknown(lang, won(now), say::percent)])
                )),
        );
    }
    tiles.push(
        Tile::new(
            cx.text(Phrase::ManageExpeditions),
            cx.count(tower.now.begun),
        )
        .against(change(
            lang,
            moved(tower.now.begun, tower.before.begun),
            Higher::Better,
        ))
        .noted(Phrase::ManagePlayersCount.fill(lang, &[&cx.count(tower.now.players)])),
    );
    let share = |runs: &Runs| {
        Share {
            games: runs.begun - runs.open.min(runs.begun),
            won: runs.conquered,
        }
        .share()
    };
    tiles.push(
        Tile::new(
            cx.text(Phrase::ManageConquered),
            cx.count(tower.now.conquered),
        )
        .against(change(
            lang,
            moved(tower.now.conquered, tower.before.conquered),
            Higher::Neither,
        ))
        .noted(say::or_unknown(lang, share(&tower.now), say::percent)),
    );
    let cleared = Plot {
        id: "cleared",
        title: cx.text(Phrase::ManageFloorsCleared),
        note: None,
        shape: Shape::Beside,
        scale: Scale::Count,
        places: (0..tower.now.cleared.len().max(tower.before.cleared.len()))
            .map(|floors| {
                (
                    Phrase::ManageFloorsCount.fill_count(lang, floors, &[&floors.to_string()]),
                    floors.to_string(),
                )
            })
            .collect(),
        along: cx.text(Phrase::ManageFloors),
        series: vec![
            Series::counts(
                cx.text(Phrase::ManageThisPeriod),
                Hue::One,
                &tower.now.cleared,
            ),
            Series::counts(
                cx.text(Phrase::ManagePeriodBefore),
                Hue::Rest,
                &tower.before.cleared,
            ),
        ],
        ..Plot::default()
    };
    let mut columns = vec![Column::text(cx.text(Phrase::ManageFloor), 5.0)];
    columns.extend(tries_columns(cx));
    let floors = Table {
        id: "floors",
        title: Some(cx.text(Phrase::ManageFloorDuels)),
        columns,
        rows: tower
            .floors
            .iter()
            .map(|floor| {
                let mut cells = vec![Cell::ordered(
                    floor.floor.to_string(),
                    f64::from(floor.floor),
                )];
                cells.extend(tries_cells(lang, &floor.tries));
                Row::new(floor.floor.to_string(), cells)
            })
            .collect(),
        per_page: 8,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    };
    let mut columns = vec![
        Column::text(cx.text(Phrase::ManageDay), 6.0),
        Column::text(cx.text(Phrase::ManageKind), 6.0).growing(0.6),
    ];
    columns.extend(tries_columns(cx));
    let tasks = Table {
        id: "tasks",
        title: Some(cx.text(Phrase::ManageTasks)),
        columns,
        rows: tasks
            .iter()
            .map(|task| {
                let day = task.starts_at.div_euclid(86_400);
                let mut cells = vec![
                    Cell::ordered(cx.clock.day(lang, day), task.starts_at as f64),
                    Cell::text(task_kind(cx, &task.kind)),
                ];
                cells.extend(tries_cells(lang, &task.tries));
                Row::new(crate::manage::central::written(task.id), cells)
            })
            .collect(),
        per_page: 10,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    };
    Ok(vec![
        Block::Tiles(tiles),
        halves(Block::Plot(cleared), Block::Table(floors)),
        Block::Table(tasks),
    ])
}

fn refused(cx: &Cx<'_>, reason: &str) -> String {
    match reason {
        "rejected" => cx.text(Phrase::ManageChatRejected),
        "busy" => cx.text(Phrase::ManageChatBusy),
        "conflict" => cx.text(Phrase::ManageChatConflict),
        "unavailable" => cx.text(Phrase::ManageChatUnavailable),
        other => other.to_owned(),
    }
}

pub(super) fn chat(cx: &Cx<'_>) -> Page {
    let Answer::ChatHealth { chat } = answer(cx, AtCentral::ChatHealth(cx.desk.days))? else {
        return Err(State::Loading);
    };
    let lang = cx.lang;
    let all = |sums: &crate::manage::central::sums::ChatSums| -> u64 {
        sums.refused.iter().map(|refused| refused.count).sum()
    };
    let (turned, was) = (all(&chat.now), all(&chat.before));
    let share = Share {
        games: chat.now.accepted + turned,
        won: turned,
    };
    let tiles = vec![
        Tile::new(
            cx.text(Phrase::ManageMessagesSent),
            cx.count(chat.now.accepted),
        )
        .against(change(
            lang,
            moved(chat.now.accepted, chat.before.accepted),
            Higher::Neither,
        )),
        Tile::new(cx.text(Phrase::ManageMessagesRefused), cx.count(turned))
            .against(change(lang, moved(turned, was), Higher::Worse))
            .noted(say::or_unknown(lang, share.share(), say::percent)),
        Tile::new(cx.text(Phrase::ManageChatAccounts), cx.count(chat.accounts))
            .noted(Phrase::ManageChatDevices.fill(lang, &[&cx.count(chat.devices)])),
    ];
    let counts = |of: fn(&crate::manage::central::sums::ChatDay) -> u64| -> Vec<u64> {
        chat.days.iter().map(of).collect()
    };
    let days = Plot {
        series: vec![
            Series::counts(
                cx.text(Phrase::ManageMessagesSent),
                Hue::One,
                &counts(|day| day.accepted),
            ),
            Series::counts(
                cx.text(Phrase::ManageMessagesRefused),
                Hue::Two,
                &counts(|day| day.refused),
            ),
        ],
        ..by_day(
            cx,
            "messages",
            Phrase::ManageMessagesADay,
            cx.days_named(chat.days.iter().map(|day| day.day)),
        )
    };
    let reasons = cx.ranking(
        "refused",
        Phrase::ManageWhyRefused,
        Phrase::ManageReason,
        Phrase::ManageMessagesHead,
        chat.now
            .refused
            .iter()
            .map(|line| (refused(cx, &line.reason), line.count)),
    );
    let mut page = vec![
        Block::Tiles(tiles),
        halves(Block::Plot(days), Block::Table(reasons)),
        Block::Note(cx.text(Phrase::ManageChatHow), Tone::Quiet),
    ];
    if let Some(since) = chat.since {
        let day = cx.clock.day(lang, since.div_euclid(86_400));
        let mut said = Phrase::ManageCountedSince.fill(lang, &[&day]);
        // A short month may end in the stop the sentence ends with.
        if said.ends_with("..") {
            said.pop();
        }
        page.push(Block::Note(said, Tone::Quiet));
    }
    Ok(page)
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
pub(super) fn gateways(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let mut found = Vec::new();
    let mut before = None;
    let mut more = false;
    for page in 0..=cx.further("gateways") {
        let wanted = Wanted::Central(AtCentral::Gateways { before });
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
        let Answer::Gateways { gateways, more: on } = &**answer else {
            break;
        };
        found.extend(gateways);
        more = *on;
        before = gateways.last().map(|gateway| gateway.id);
        if !more {
            break;
        }
    }
    let listed = match cx.know(&Wanted::Directory) {
        Some(Answered::Directory(listed)) => listed.as_slice(),
        _ => &[],
    };
    let rows = found
        .iter()
        .map(|gateway| {
            let counts = listed
                .iter()
                .find(|line| line.origin == gateway.origin)
                .and_then(|line| line.counts);
            let (state, tone) = match gateway.state {
                Approval::Approved => (Phrase::ManageIsApproved, Tone::Good),
                Approval::Disabled => (Phrase::ManageIsDisabled, Tone::Bad),
                Approval::Pending => (Phrase::ManageIsPending, Tone::Warn),
            };
            let owner = handle(gateway.owner_name.as_deref(), gateway.owner_tag);
            let seen = if gateway.online {
                Cell::text(cx.text(Phrase::ManageOnline)).meant(Tone::Good)
            } else {
                gateway.last_seen.map_or_else(
                    || Cell::unknown(lang),
                    |at| Cell::ordered(cx.clock.moment(lang, at), at as f64).meant(Tone::Quiet),
                )
            };
            let count = |of: fn((u32, u32, u32)) -> u32| {
                counts.map_or_else(
                    || Cell::unknown(lang),
                    |counts| Cell::count(lang, u64::from(of(counts))),
                )
            };
            let name = if gateway.name.is_empty() {
                gateway.origin.clone()
            } else {
                gateway.name.clone()
            };
            let order = |enabled: bool, word: Phrase| {
                let act = Act::Ask(Intent::GatewayApproval {
                    gateway: gateway.id,
                    name: name.clone(),
                    enabled,
                });
                if enabled {
                    Control::press(cx.text(word), act)
                } else {
                    danger(cx, word, act)
                }
            };
            let mut row = Row::new(
                gateway.origin.clone(),
                vec![
                    Cell::text(name.clone()),
                    Cell::address(&gateway.origin).meant(Tone::Quiet),
                    Cell::text(cx.text(state)).meant(tone),
                    seen,
                    count(|(players, _, _)| players),
                    count(|(_, _, games)| games),
                    match (gateway.ranked, gateway.matches) {
                        (true, Some(matches)) => Cell::count(lang, u64::from(matches)),
                        (true, None) => Cell::yes(lang, true),
                        (false, _) => Cell::unknown(lang),
                    },
                    Cell::text(gateway.version.clone()),
                    owner.map_or_else(|| Cell::unknown(lang), Cell::text),
                ],
            );
            row.opens = Some(Act::Open(super::Detail::Gateway(gateway.id)));
            // The official one is not switched from here.
            if !gateway.official {
                if let Some(matches) = gateway.matches.filter(|_| gateway.ranked) {
                    let stop = Order::StopHosting {
                        gateway: gateway.id,
                        name: name.clone(),
                        matches,
                        alone: gateway.matches_alone,
                    };
                    let act = Act::Ask(Intent::AtCentral(stop));
                    row.presses.push(danger(cx, Phrase::ManageStopHosting, act));
                }
                row.presses.push(if gateway.state == Approval::Approved {
                    order(false, Phrase::ManageDisable)
                } else {
                    order(true, Phrase::ManageApprove)
                });
            }
            row
        })
        .collect();
    Ok(vec![
        Block::Table(Table {
            id: "gateways",
            title: Some(format!(
                "{} · {}",
                cx.text(Phrase::ManageTabGateways),
                found.len()
            )),
            columns: vec![
                Column::text(cx.text(Phrase::ManageSortName), 9.0).growing(1.2),
                Column::text(cx.text(Phrase::ManageAddress), 10.0)
                    .growing(1.4)
                    .spare(4),
                Column::text(cx.text(Phrase::ManageState), 9.5).growing(0.4),
                Column::text(cx.text(Phrase::ManageSeen), 9.5)
                    .growing(0.5)
                    .spare(1),
                Column::number(cx.text(Phrase::ManageTabPlayers), 5.0).spare(2),
                Column::number(cx.text(Phrase::ManageGames), 4.5).spare(3),
                Column::number(cx.text(Phrase::ManageRankedThere), 5.5).spare(7),
                Column::text(cx.text(Phrase::ManageBuild), 5.0)
                    .growing(0.3)
                    .spare(6),
                Column::text(cx.text(Phrase::ManageOwner), 7.0)
                    .growing(0.6)
                    .spare(5),
            ],
            rows,
            per_page: 15,
            more,
            empty: Some(cx.text(Phrase::ManageNotFound)),
            ..Table::default()
        }),
        Block::Note(cx.text(Phrase::ManageClaims), Tone::Quiet),
    ])
}

fn who(cx: &Cx<'_>, who: &Who) -> Cell {
    handle(who.display_name.as_deref(), who.tag).map_or_else(
        || Cell::text(cx.text(Phrase::ManageUnnamed)).meant(Tone::Quiet),
        Cell::text,
    )
}

/// Keep Central's key for inspection even when the action is newer than the client.
fn deed(lang: Lang, action: &str) -> Cell {
    let phrase = match action {
        "account.admin_granted" => Phrase::ManageDidAdminGranted,
        "account.admin_removed" => Phrase::ManageDidAdminRemoved,
        "account.reset_issued" => Phrase::ManageDidResetIssued,
        "account.tag_changed" => Phrase::ManageDidTagChanged,
        "account.locked" => Phrase::ManageDidLocked,
        "account.erased" => Phrase::ManageDidErased,
        "account.signed_out" => Phrase::ManageDidSignedOut,
        "account.ranked_barred" => Phrase::ManageDidBarred,
        "account.ranked_bar_lifted" => Phrase::ManageDidBarLifted,
        "ai.created" => Phrase::ManageDidAiCreated,
        "ai.changed" => Phrase::ManageDidAiChanged,
        "ai.enabled" => Phrase::ManageDidAiEnabled,
        "ai.disabled" => Phrase::ManageDidAiDisabled,
        "ai.removed" => Phrase::ManageDidAiRemoved,
        "ai.settings_changed" => Phrase::ManageDidAiSettings,
        "ai.rating_set" => Phrase::ManageDidAiRating,
        "ai.deck_added" => Phrase::ManageDidAiDeckAdded,
        "ai.deck_changed" => Phrase::ManageDidAiDeckChanged,
        "ai.deck_removed" => Phrase::ManageDidAiDeckRemoved,
        "ai.prompt_changed" => Phrase::ManageDidAiPrompt,
        "ai.deck_rules_changed" => Phrase::ManageDidAiDeckRules,
        "ai.league_changed" => Phrase::ManageDidAiLeague,
        "ai.runner_token_created" => Phrase::ManageDidRunnerTokenCreated,
        "ai.runner_token_revoked" => Phrase::ManageDidRunnerTokenRevoked,
        "assistant.settings_changed" => Phrase::ManageDidAssistantSettings,
        "picture.kept" => Phrase::ManageDidPictureKept,
        "picture.removed" => Phrase::ManageDidPictureRemoved,
        "picture.blocked" => Phrase::ManageDidPictureBlocked,
        "picture.unblocked" => Phrase::ManageDidPictureUnblocked,
        "report_token.created" => Phrase::ManageDidReportTokenCreated,
        "report_token.revoked" => Phrase::ManageDidReportTokenRevoked,
        "gateway.approved" => Phrase::ManageDidApproved,
        "gateway.disabled" => Phrase::ManageDidDisabled,
        "gateway.ranked_verified" => Phrase::ManageDidRankedVerified,
        "gateway.ranked_revoked" => Phrase::ManageDidRankedRevoked,
        "gateway.token_revoked" => Phrase::ManageDidTokenRevoked,
        "gateway.order_signed" => Phrase::ManageDidOrderSigned,
        "registration.opened" => Phrase::ManageDidRegistrationOpened,
        "registration.closed" => Phrase::ManageDidRegistrationClosed,
        "report.status" => Phrase::ManageDidReportStatus,
        "report.note" => Phrase::ManageDidReportNote,
        _ => Phrase::ManageOtherAction,
    };
    Cell {
        hint: Some(action.to_owned()),
        caption: (phrase == Phrase::ManageOtherAction).then(|| action.to_owned()),
        ..Cell::text(phrase.text(lang))
    }
}

pub(super) fn audit(cx: &Cx<'_>) -> Page {
    history(cx, None)
}

pub(super) fn history(cx: &Cx<'_>, account: Option<crate::manage::central::Id>) -> Page {
    let lang = cx.lang;
    let mut found = Vec::new();
    let mut before = None;
    let mut more = false;
    for page in 0..=cx.further("audit") {
        let wanted = Wanted::Central(AtCentral::Audit { account, before });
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
        let Answer::Audit { events, more: on } = &**answer else {
            break;
        };
        found.extend(events);
        more = *on;
        before = events.last().map(|event| event.id);
        if !more {
            break;
        }
    }
    let rows = found
        .iter()
        .map(|event| {
            let about = match (&event.account, &event.gateway) {
                (Some(account), _) => who(cx, account),
                (None, Some(gateway)) => Cell::text(gateway.clone()),
                (None, None) => Cell::unknown(lang),
            };
            Row::new(
                crate::manage::central::written(event.id),
                vec![
                    Cell::ordered(cx.clock.moment(lang, event.at), event.at as f64),
                    event.actor.as_ref().map_or_else(
                        || Cell::text(cx.text(Phrase::ManageServerOrTool)).meant(Tone::Quiet),
                        |actor| who(cx, actor),
                    ),
                    deed(lang, &event.action),
                    about,
                ],
            )
        })
        .collect();
    Ok(vec![Block::Table(Table {
        id: "audit",
        searched: account.is_some(),
        columns: vec![
            Column::text(cx.text(Phrase::ManageWhen), 8.0).growing(0.6),
            Column::text(cx.text(Phrase::ManageWho), 10.0).growing(1.5),
            Column::text(cx.text(Phrase::ManageDidWhat), 12.0).growing(1.6),
            Column::text(cx.text(Phrase::ManageAbout), 8.0),
        ],
        rows,
        per_page: 15,
        more,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    })])
}
