//! How the gateway is right now: its overview and its tables.

use super::super::moments::seconds;
use super::super::orders::Intent;
use super::super::seated::{rated, with_rating};
use super::super::{Answered, Question, Wanted};
use super::{
    Act, Block, Cell, Column, Control, Cx, Detail, Fact, Page, Phrase, Plot, Row, Scale, Series,
    State, Table, Tile, Tone, by_day, danger, fact, format, halves, hue, kind, part, reasons,
};
use crate::manage::answers::{Agent, Metrics, Seat, Stage};
use crate::manage::central::Rated;
use crate::manage::database::Backup;
use crate::manage::games::Played;
use crate::manage::tables::TableNow;
use crate::manage::{GameSort, Kind, Live, game_rows, say};

/// The front page of a gateway from before `GET /manage/today`.
pub(super) fn overview(cx: &Cx<'_>) -> Page {
    let Answered::Overview(overview) = cx.get(&Wanted::Overview)? else {
        return Err(State::Loading);
    };
    let lang = cx.lang;
    let stats = &overview.stats;
    let count = |phrase: Phrase, count: u64| phrase.fill(lang, &[&cx.count(count)]);
    let week = |count: u64| Phrase::ManageInSevenDays.fill(lang, &[&cx.count(count)]);
    let mut tiles = vec![
        Tile::new(
            cx.text(Phrase::ManageOnline),
            cx.count(stats.online.players),
        )
        .noted(format!(
            "{} · {}",
            count(Phrase::ManageInLobby, stats.online.in_lobby),
            count(Phrase::ManageAtTables, stats.online.seated)
        )),
        Tile::new(
            cx.text(Phrase::ManageRunningGames),
            cx.count(stats.games.running),
        )
        .noted(count(Phrase::ManageOpenTables, stats.games.waiting)),
        Tile::new(
            cx.text(Phrase::ManageGamesToday),
            cx.count(stats.games.started.today_utc),
        )
        .noted(week(stats.games.started.last_7d)),
        Tile::new(
            cx.text(Phrase::ManageNewAccountsToday),
            cx.count(stats.accounts.created.today_utc),
        )
        .noted(week(stats.accounts.created.last_7d)),
        Tile::new(
            cx.text(Phrase::ManageAccounts),
            cx.count(stats.accounts.registered),
        )
        .noted(count(Phrase::ManageGuestsNow, stats.guests.live)),
        Tile::new(
            cx.text(Phrase::ManageUptime),
            say::duration(lang, stats.gateway.uptime_secs),
        )
        .noted(stats.gateway.build.version.clone()),
    ];
    tiles.extend(machine(cx));
    let mut blocks = vec![Block::Tiles(tiles)];
    if !cx.desk.older {
        blocks.push(part(played(cx)));
    }
    Ok(blocks)
}

/// The machine in short.
fn machine(cx: &Cx<'_>) -> Vec<Tile> {
    let lang = cx.lang;
    let measured = match cx.know(&Wanted::Metrics) {
        Some(Answered::Metrics(metrics)) => Some(&**metrics),
        _ => None,
    };
    let mut tiles = Vec::new();
    if let Some(metrics) = measured {
        tiles.extend(used(cx, metrics));
    }
    if let Some(Answered::Live(live)) = cx.know(&Wanted::Live) {
        tiles.push(engines(cx, &live.agents));
    }
    if !cx.desk.older
        && let Some(Answered::Server(server)) =
            cx.know(&Wanted::Gateway(Question::Server { hours: 1 }))
    {
        let failed = server.errors.last_hour;
        tiles.push(
            Tile::new(cx.text(Phrase::ManageFailedRequests), cx.count(failed))
                .noted(cx.text(Phrase::ManageLastHour))
                .meant(if failed > 0 { Tone::Warn } else { Tone::Plain }),
        );
        if let Some(at) = server.backup.as_ref().and_then(|b| seconds(&b.at)) {
            let ago = cx.clock.since(at);
            tiles.push(
                Tile::new(cx.text(Phrase::ManageLastBackup), cx.clock.moment(lang, at))
                    .noted(Phrase::ManageAgo.fill(lang, &[&say::duration(lang, ago)]))
                    .meant(if ago > Backup::LATE {
                        Tone::Bad
                    } else {
                        Tone::Plain
                    }),
            );
        }
    }
    tiles
}

/// The processor, the memory and the disk with how far each is used.
#[expect(clippy::cast_precision_loss, reason = "shares of bytes")]
pub(super) fn used(cx: &Cx<'_>, metrics: &Metrics) -> Vec<Tile> {
    let lang = cx.lang;
    let Some(sample) = &metrics.now else {
        return Vec::new();
    };
    let part = |label: Phrase, used: Option<u64>, total: Option<u64>| {
        let share = used
            .zip(total.filter(|total| *total > 0))
            .map(|(used, total)| used as f64 / total as f64);
        let tile = Tile::new(
            cx.text(label),
            share.map_or_else(
                || say::or_unknown(lang, used, say::bytes),
                |share| say::percent(lang, share),
            ),
        )
        .metered(share)
        .meant(full(share));
        match (used, total) {
            (Some(used), Some(total)) => tile.noted(
                Phrase::ManageOfTotal
                    .fill(lang, &[&say::bytes(lang, used), &say::bytes(lang, total)]),
            ),
            _ => tile,
        }
    };
    vec![
        Tile::new(
            cx.text(Phrase::ManageCpu),
            say::or_unknown(lang, sample.cpu, say::percent),
        )
        .metered(sample.cpu)
        .meant(full(sample.cpu))
        .noted(Phrase::ManageCores.fill(lang, &[&metrics.cores.to_string()])),
        part(
            Phrase::ManageMemory,
            sample.mem_used,
            metrics.host.mem_total,
        ),
        part(
            Phrase::ManageDisk,
            sample.disk_used,
            metrics.host.disk_total,
        ),
    ]
}

/// How far used is too far.
pub(super) fn full(share: Option<f64>) -> Tone {
    match share {
        Some(share) if share >= 0.95 => Tone::Bad,
        Some(share) if share >= 0.85 => Tone::Warn,
        _ => Tone::Plain,
    }
}

/// How many games the engine hosts play, of how many they could.
pub(super) fn engines(cx: &Cx<'_>, agents: &[Agent]) -> Tile {
    let games: u64 = agents.iter().map(|agent| u64::from(agent.games)).sum();
    let places: u64 = agents.iter().map(|agent| u64::from(agent.capacity)).sum();
    let share = (places > 0).then_some(games as f64 / places as f64);
    let tile = Tile::new(
        cx.text(Phrase::ManageEnginesBusy),
        Phrase::ManageOfTotal.fill(cx.lang, &[&cx.count(games), &cx.count(places)]),
    )
    .metered(share)
    .meant(full(share));
    if agents.is_empty() {
        tile.noted(cx.text(Phrase::ManageNoEngineHost))
            .meant(Tone::Bad)
    } else {
        tile.noted(Phrase::ManageEngineHosts.fill_count(
            cx.lang,
            agents.len(),
            &[&agents.len().to_string()],
        ))
    }
}

/// The games and the players of each of the last thirty days.
fn played(cx: &Cx<'_>) -> Result<Block, State> {
    let Answered::Statistics(sums) = cx.at_gateway(Question::Statistics { days: 30 })? else {
        return Err(State::Loading);
    };
    Ok(halves(
        Block::Plot(games_by_day(cx, &sums.daily)),
        Block::Plot(players_by_day(cx, &sums.daily)),
    ))
}

/// The games of each day by their kind. A day opens its games.
pub(super) fn games_by_day(cx: &Cx<'_>, daily: &crate::manage::statistics::Daily) -> Plot {
    let numbers: Vec<i64> = daily
        .day
        .iter()
        .map(|day| super::super::moments::day_number(day).unwrap_or(0))
        .collect();
    let series = Played::ALL
        .into_iter()
        .filter_map(|which| {
            let days = daily.kinds.iter().find(|days| days.kind == which)?;
            days.games
                .iter()
                .any(|games| *games > 0)
                .then(|| Series::counts(kind(cx.lang, which), hue(which), &days.games))
        })
        .collect();
    Plot {
        series,
        opens: numbers.iter().map(|day| Act::GamesOf(*day)).collect(),
        ..by_day(
            cx,
            "games-by-day",
            Phrase::ManageGamesADay,
            cx.days_named(numbers.iter().copied()),
        )
    }
}

pub(super) fn players_by_day(cx: &Cx<'_>, daily: &crate::manage::statistics::Daily) -> Plot {
    let numbers = daily
        .day
        .iter()
        .map(|day| super::super::moments::day_number(day).unwrap_or(0));
    Plot {
        shape: super::Shape::Lines,
        series: vec![Series::counts(
            cx.text(Phrase::ManageTabPlayers),
            super::Hue::One,
            &daily.players,
        )],
        note: Some(cx.text(Phrase::ManageWithoutRanked)),
        ..by_day(
            cx,
            "players-by-day",
            Phrase::ManagePlayersADay,
            cx.days_named(numbers),
        )
    }
}

fn answer(cx: &Cx<'_>, wanted: &Wanted) -> Option<TablesNow> {
    match cx.know(wanted)? {
        Answered::Tables(tables) => Some(TablesNow(tables.tables.clone())),
        _ => None,
    }
}

/// The part of the tables the newer gateways say more of.
struct TablesNow(Vec<TableNow>);

impl TablesNow {
    fn of(&self, id: &str) -> Option<&TableNow> {
        self.0.iter().find(|table| table.id == id)
    }
}

fn live<'a>(cx: &Cx<'a>) -> Result<&'a Live, State> {
    match cx.get(&Wanted::Live)? {
        Answered::Live(live) => Ok(live),
        _ => Err(State::Loading),
    }
}

/// Who sits at `seat` of `seats`, at the table `game`.
fn sitter(cx: &Cx<'_>, game: &str, seats: &[Seat], seat: u8) -> String {
    seats.get(usize::from(seat)).map_or_else(
        || Phrase::ManageSeat.fill(cx.lang, &[&(u16::from(seat) + 1).to_string()]),
        |sits| cx.sitter(game, usize::from(seat), sits),
    )
}

/// Asks who plays the ranked games of `live`.
fn asks_who_plays(cx: &Cx<'_>, live: &Live) {
    let ranked = live
        .tables
        .iter()
        .filter(|table| table.kind == Kind::Ranked);
    cx.asks_who_sits(ranked.map(|table| table.id.as_str()));
}

/// How long something has been so at `now`, a moment of the server's.
fn since(cx: &Cx<'_>, now: &str, at: &str) -> Option<u64> {
    let now = seconds(now).unwrap_or(cx.clock.now);
    u64::try_from(now - seconds(at)?).ok()
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
pub(super) fn tables(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    controls.push(cx.find(Phrase::ManageFindGame));
    let live = live(cx)?;
    asks_who_plays(cx, live);
    let sample = match cx.know(&Wanted::Metrics) {
        Some(Answered::Metrics(metrics)) => metrics.now.as_ref(),
        _ => None,
    };
    let more = answer(cx, &Wanted::Gateway(Question::Tables));
    let rows = game_rows(live, sample, "", GameSort::Newest)
        .into_iter()
        .map(|row| {
            let now = more.as_ref().and_then(|more| more.of(&row.id));
            let waits: Vec<String> = now.map_or_else(Vec::new, |now| {
                now.asked
                    .iter()
                    .map(|asked| {
                        let who = sitter(cx, &row.id, &row.seats, asked.seat);
                        match since(cx, &live.at, &asked.since) {
                            Some(secs) => format!("{who} ({})", say::duration(lang, secs)),
                            None => who,
                        }
                    })
                    .collect()
            });
            let away: Vec<String> = now.map_or_else(Vec::new, |now| {
                now.away
                    .iter()
                    .map(|away| sitter(cx, &row.id, &row.seats, away.seat))
                    .collect()
            });
            let people: Vec<String> = row
                .seats
                .iter()
                .enumerate()
                .filter(|(_, seat)| !seat.free())
                .map(|(at, seat)| {
                    cx.seated(&row.id, at).map_or_else(
                        || say::sitter(lang, seat),
                        |player| with_rating(lang, player),
                    )
                })
                .collect();
            let or_none = |list: Vec<String>, tone: Tone| {
                if list.is_empty() {
                    Cell::unknown(lang)
                } else {
                    Cell::text(list.join(", ")).meant(tone)
                }
            };
            let state = say::stage(lang, row.stage)
                .map_or_else(|| cx.text(Phrase::ManagePlayed), str::to_owned);
            let cells = vec![
                Cell::text(row.name.clone()),
                Cell::text(say::kind(lang, row.kind)),
                Cell::text(state),
                Cell::text(people.join(", ")),
                or_none(waits, Tone::Plain),
                or_none(away, Tone::Warn),
                Cell::length(lang, row.age),
                Cell::count(lang, u64::from(row.spectators)),
                row.cpu.map_or_else(
                    || Cell::unknown(lang),
                    |cpu| Cell::number(say::percent(lang, cpu), cpu),
                ),
                row.rss.map_or_else(
                    || Cell::unknown(lang),
                    |rss| Cell::number(say::bytes(lang, rss), rss as f64),
                ),
                row.answer_ms.map_or_else(
                    || Cell::unknown(lang),
                    |ms| Cell::number(say::millis(lang, ms), ms),
                ),
            ];
            Row {
                // Its own page says why another one cannot be watched.
                presses: row
                    .watch
                    .is_none()
                    .then(|| Control::press(cx.text(Phrase::Watch), Act::Follow(row.id.clone())))
                    .into_iter()
                    .collect(),
                ..Row::new(row.id.clone(), cells).opening(Act::Open(Detail::Table(row.id)))
            }
        })
        .collect();
    let columns = vec![
        Column::text(cx.text(Phrase::ManageTable), 13.0),
        Column::text(cx.text(Phrase::ManageKind), 9.0)
            .growing(0.4)
            .spare(5),
        Column::text(cx.text(Phrase::ManageState), 7.0)
            .growing(0.4)
            .spare(4),
        Column::text(cx.text(Phrase::ManageTabPlayers), 18.0).growing(1.6),
        Column::text(cx.text(Phrase::ManageWaitsFor), 9.0).spare(2),
        Column::text(cx.text(Phrase::ManageAway), 6.0)
            .growing(0.6)
            .spare(3),
        Column::number(cx.text(Phrase::ManageSince), 6.0).spare(1),
        Column::number(cx.text(Phrase::ManageSpectators), 5.5).spare(9),
        Column::number(cx.text(Phrase::ManageCpu), 4.5).spare(7),
        Column::number(cx.text(Phrase::ManageMemory), 6.0).spare(8),
        Column::number(cx.text(Phrase::ManageAnswer), 6.0).spare(6),
    ];
    let mut blocks = vec![Block::Table(Table {
        id: "tables",
        columns,
        rows,
        per_page: 15,
        empty: Some(cx.text(Phrase::ManageNoGames)),
        ..Table::default()
    })];
    blocks.push(Block::Note(cx.text(Phrase::ManageUnseenNote), Tone::Quiet));
    blocks.push(Block::Note(cx.text(Phrase::ManageNoChat), Tone::Quiet));
    if live.tables.iter().any(|table| table.kind == Kind::Ranked) {
        blocks.extend(cx.why_nameless());
    }
    if live.more_tables > 0 {
        blocks.push(Block::Note(
            Phrase::ManageMoreTables.fill_count(
                lang,
                live.more_tables,
                &[&live.more_tables.to_string()],
            ),
            Tone::Warn,
        ));
    }
    Ok(blocks)
}

#[expect(clippy::too_many_lines, reason = "one table from top to bottom")]
pub(super) fn table(cx: &Cx<'_>, id: &str) -> Page {
    let lang = cx.lang;
    let live = live(cx)?;
    let sample = match cx.know(&Wanted::Metrics) {
        Some(Answered::Metrics(metrics)) => metrics.now.as_ref(),
        _ => None,
    };
    let Some(row) = game_rows(live, sample, "", GameSort::Newest)
        .into_iter()
        .find(|row| row.id == id)
    else {
        return Ok(vec![super::nothing(cx, Phrase::ManageTableGone)]);
    };
    let more = answer(cx, &Wanted::Gateway(Question::Tables));
    let now = more.as_ref().and_then(|more| more.of(id));
    let playing = row.stage == Stage::Playing;
    let mut facts = vec![
        Fact::new(cx.text(Phrase::ManageKind), say::kind(lang, row.kind)),
        Fact::new(
            cx.text(Phrase::ManageState),
            say::stage(lang, row.stage)
                .map_or_else(|| cx.text(Phrase::ManagePlayed), str::to_owned),
        ),
        Fact::new(
            cx.text(Phrase::ManageSince),
            say::or_unknown(lang, row.age, say::duration),
        ),
    ];
    facts.extend(fact(cx, Phrase::RoomHost, row.host.clone()));
    if !row.formats.is_empty() {
        let formats: Vec<String> = row
            .formats
            .iter()
            .map(|key| format(lang, Some(key)))
            .collect();
        facts.push(Fact::new(cx.text(Phrase::CheckFormat), formats.join(", ")));
    }
    facts.push(Fact::new(
        cx.text(Phrase::ManageSpectators),
        row.spectators.to_string(),
    ));
    if let Some(turn) = now.and_then(|now| now.turn) {
        facts.push(Fact::new(cx.text(Phrase::PictureTurn), turn.to_string()));
    }
    if playing {
        facts.extend(fact(
            cx,
            Phrase::ManageCpu,
            row.cpu.map(|cpu| say::percent(lang, cpu)),
        ));
        facts.extend(fact(
            cx,
            Phrase::ManageMemory,
            row.rss.map(|rss| say::bytes(lang, rss)),
        ));
        facts.extend(fact(
            cx,
            Phrase::ManageAnswer,
            row.answer_ms.map(|ms| say::millis(lang, ms)),
        ));
    }
    if row.kind == Kind::Ranked {
        cx.asks_who_sits([id]);
    }
    let ranked = (0..row.seats.len()).any(|at| cx.seated(id, at).is_some());
    let life = now.and_then(|now| now.life.as_ref());
    let chairs = row
        .seats
        .iter()
        .enumerate()
        .map(|(at, seat)| {
            let asked =
                now.and_then(|now| now.asked.iter().find(|asked| usize::from(asked.seat) == at));
            let away =
                now.and_then(|now| now.away.iter().find(|away| usize::from(away.seat) == at));
            let (state, tone) = match (away, asked) {
                (Some(away), _) => {
                    let gone = since(cx, &live.at, &away.since).unwrap_or(0);
                    let gone = Phrase::ManageAwayFor.fill(lang, &[&say::duration(lang, gone)]);
                    let until = away.until.as_deref().and_then(seconds);
                    let state = until.map_or(gone.clone(), |until| {
                        let house =
                            Phrase::ManageHouseFrom.fill(lang, &[&cx.clock.moment(lang, until)]);
                        format!("{gone} · {house}")
                    });
                    (state, Tone::Warn)
                }
                (None, Some(asked)) => {
                    let secs = since(cx, &live.at, &asked.since).unwrap_or(0);
                    let state = Phrase::ManageThinksFor.fill(lang, &[&say::duration(lang, secs)]);
                    (state, Tone::Plain)
                }
                (None, None) if seat.free() => (cx.text(Phrase::ManageFree), Tone::Quiet),
                (None, None) => ("–".to_owned(), Tone::Quiet),
            };
            let name = if seat.free() {
                Cell::unknown(lang)
            } else {
                Cell::text(cx.sitter(id, at, seat))
            };
            let mut cells = vec![
                Cell::ordered((at + 1).to_string(), at as f64),
                name.clone(),
                Cell::text(state).meant(tone),
            ];
            if let Some(life) = life {
                cells.push(life.get(at).map_or_else(
                    || Cell::unknown(lang),
                    |life| Cell::number(life.to_string(), f64::from(*life)),
                ));
            }
            let player = cx.seated(id, at);
            if ranked {
                let rating = |of: Option<Rated>| {
                    of.map_or_else(|| Cell::unknown(lang), |of| Cell::text(rated(lang, of)))
                };
                let deck = player.and_then(|player| player.deck.as_ref());
                cells.push(rating(player.and_then(|player| player.rating)));
                cells.push(
                    deck.and_then(|deck| deck.title.as_ref())
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                );
                cells.push(rating(deck.and_then(|deck| deck.rating)));
            }
            let person = seat
                .account_id
                .as_ref()
                .filter(|id| uuid::Uuid::parse_str(id).is_ok());
            let mut line = Row::new(at.to_string(), cells);
            line.opens = player.map(|player| super::ladder::account(player.account));
            if let Some(account) = person {
                line.opens = Some(Act::Open(Detail::Player(account.clone())));
                if now.is_some_and(|now| now.remove) {
                    line.presses.push(danger(
                        cx,
                        Phrase::ManageRemove,
                        Act::Ask(Intent::Remove {
                            game: row.id.clone(),
                            table: row.name.clone(),
                            account: account.clone(),
                            name: name.text,
                        }),
                    ));
                }
            }
            line
        })
        .collect();
    let mut columns = vec![
        Column::text(cx.text(Phrase::ManageSeatNumber), 3.0).growing(0.1),
        Column::text(cx.text(Phrase::ProfilePlayer), 9.0),
        Column::text(cx.text(Phrase::ManageState), 10.0).growing(1.6),
    ];
    if life.is_some() {
        columns.push(Column::number(cx.text(Phrase::ManageLife), 4.0));
    }
    if ranked {
        columns.extend([
            Column::text(cx.text(Phrase::ManageElo), 8.0).growing(0.6),
            Column::text(cx.text(Phrase::ChairDeck), 9.0)
                .growing(1.0)
                .spare(1),
            Column::text(cx.text(Phrase::ManageDeckElo), 8.0)
                .growing(0.6)
                .spare(2),
        ]);
    }
    let end = if playing {
        Phrase::ManageEnd
    } else {
        Phrase::ManageCloseTable
    };
    let mut acts = vec![
        Control::press(cx.text(Phrase::ManageFollow), Act::Follow(row.id.clone()))
            .unless(row.watch.map(|why| say::barred(lang, why).to_owned())),
    ];
    if let Some(now) = now {
        acts.push(
            Control::press(
                cx.text(Phrase::ManageSay),
                Act::Ask(Intent::Say {
                    game: row.id.clone(),
                    name: row.name.clone(),
                }),
            )
            .unless((!now.say).then(|| cx.text(Phrase::ManageSayNot))),
        );
    }
    acts.push(
        danger(
            cx,
            end,
            Act::Ask(Intent::Close {
                game: row.id.clone(),
                name: row.name.clone(),
                kind: row.kind,
                stage: row.stage,
            }),
        )
        .unless(
            row.close
                .map(|why| say::unclosed(lang, row.stage, why).to_owned()),
        ),
    );
    if playing {
        let stop = super::super::own::Own::Stop {
            game: row.id.clone(),
            name: row.name.clone(),
            ranked,
        };
        acts.push(
            danger(cx, Phrase::ManageStopHere, Act::Ask(Intent::Own(stop))).unless(
                row.close
                    .map(|why| say::unclosed(lang, row.stage, why).to_owned()),
            ),
        );
    }
    let mut page = vec![Block::Heading(row.name.clone())];
    let why = reasons(&acts);
    page.push(Block::Controls(acts));
    page.extend(why);
    page.push(Block::Facts(facts));
    page.push(Block::Table(Table {
        id: "chairs",
        title: Some(cx.text(Phrase::ManageChairs)),
        columns,
        rows: chairs,
        per_page: 12,
        searched: true,
        ..Table::default()
    }));
    if row.kind == Kind::Ranked {
        page.extend(cx.why_nameless());
    }
    Ok(page)
}

/// The scale of what an engine host uses.
pub(super) const BYTES: Scale = Scale::Bytes;
