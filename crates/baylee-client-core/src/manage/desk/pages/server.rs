//! The machine: what it carried over the last hours, its engines, its backup.

use super::super::moments::seconds;
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::now::{BYTES, engines as engines_busy, full, used};
use super::{
    Block, Cell, Column, Control, Cx, Hue, Page, Phrase, Plot, Row, Scale, Series, Shape, State,
    Table, Tile, Tone, halves,
};
use crate::manage::answers::{Agent, Metrics};
use crate::manage::history::Column as Measured;
use crate::manage::say;
use crate::manage::server::{CardTable, Server, ServerHistory};

/// How many places the last hour is drawn in where the gateway keeps only
/// that.
const HOUR_PLACES: usize = 60;

fn metrics<'a>(cx: &Cx<'a>) -> Option<&'a Metrics> {
    match cx.know(&Wanted::Metrics)? {
        Answered::Metrics(metrics) => Some(metrics),
        _ => None,
    }
}

pub(super) fn server(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let agents = match cx.know(&Wanted::Live) {
        Some(Answered::Live(live)) => live.agents.as_slice(),
        _ => &[],
    };
    if cx.desk.older {
        let Some(metrics) = metrics(cx) else {
            return cx.get(&Wanted::Metrics).map(|_| Vec::new());
        };
        let mut page = vec![Block::Tiles(tiles(cx, metrics, None))];
        page.extend(last_hour(cx, metrics));
        page.push(Block::Table(hosts(cx, agents)));
        return Ok(page);
    }
    controls.push(cx.hours());
    let Answered::Server(server) = cx.at_gateway(Question::Server {
        hours: cx.desk.hours,
    })?
    else {
        return Err(State::Loading);
    };
    let mut page = Vec::new();
    if let Some(metrics) = metrics(cx) {
        let mut tiles = tiles(cx, metrics, Some(server));
        tiles.push(engines_busy(cx, agents));
        page.push(Block::Tiles(tiles));
    }
    page.extend(over_time(cx, server));
    page.push(halves(
        Block::Table(engines(cx, server)),
        Block::Table(hosts(cx, agents)),
    ));
    Ok(page)
}

/// What is used right now.
fn tiles(cx: &Cx<'_>, metrics: &Metrics, server: Option<&Server>) -> Vec<Tile> {
    let lang = cx.lang;
    let mut tiles = used(cx, metrics);
    if let Some(sample) = &metrics.now {
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageDatabase),
                say::or_unknown(lang, sample.db_ms, say::millis),
            )
            .noted(format!(
                "{}: {}",
                cx.text(Phrase::ManageDatabaseSize),
                say::or_unknown(lang, metrics.host.db_size, say::bytes)
            )),
        );
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageConnections),
                say::or_unknown(lang, sample.sockets, |lang, count| {
                    lang.grouped(u64::from(count))
                }),
            )
            .noted(format!(
                "{}: {}",
                cx.text(Phrase::ManageRequests),
                say::per_second(lang, sample.requests)
            )),
        );
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageAnswer),
                say::or_unknown(lang, sample.answer_ms, say::millis),
            )
            .noted(format!(
                "{}: {}",
                cx.text(Phrase::ManageMessages),
                say::per_second(lang, sample.frames)
            )),
        );
        let traffic = |rate: Option<f64>| say::or_unknown(lang, rate, say::byte_rate);
        tiles.push(
            Tile::new(cx.text(Phrase::ManageNetwork), traffic(sample.net_out))
                .noted(Phrase::ManageReceived.fill(lang, &[&traffic(sample.net_in)])),
        );
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageGateway),
                say::or_unknown(lang, sample.gateway_cpu, say::percent),
            )
            .noted(say::or_unknown(lang, sample.gateway_rss, say::bytes))
            .meant(full(sample.gateway_cpu)),
        );
    }
    if let Some(server) = server {
        let errors = server.errors;
        let worst = if errors.last_5m > 0 {
            Tone::Bad
        } else if errors.last_hour > 0 {
            Tone::Warn
        } else {
            Tone::Plain
        };
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageFailedRequests),
                cx.count(errors.last_hour),
            )
            .noted(Phrase::ManageErrorsIn.fill(
                lang,
                &[&cx.count(errors.last_5m), &cx.count(errors.last_24h)],
            ))
            .meant(worst),
        );
        tiles.extend(server.card_table.map(|table| card_table(cx, table)));
        let backup = server.backup.as_ref().and_then(|b| seconds(&b.at));
        tiles.push(backup.map_or_else(
            || {
                Tile::new(cx.text(Phrase::ManageLastBackup), "–")
                    .noted(cx.text(Phrase::ManageUnknown))
            },
            |at| {
                let ago = cx.clock.since(at);
                Tile::new(cx.text(Phrase::ManageLastBackup), cx.clock.moment(lang, at))
                    .noted(Phrase::ManageAgo.fill(lang, &[&say::duration(lang, ago)]))
            },
        ));
        if let Some(at) = seconds(&server.started_at) {
            tiles.push(
                Tile::new(
                    cx.text(Phrase::ManageUptime),
                    say::duration(lang, cx.clock.since(at)),
                )
                .noted(cx.clock.moment(lang, at)),
            );
        }
    }
    tiles
}

/// The table decks are checked against. Without one the gateway checks no
/// deck and hosts no ranked game, which nothing else here would show.
fn card_table(cx: &Cx<'_>, table: CardTable) -> Tile {
    let lang = cx.lang;
    let trouble = table
        .retry_secs
        .map(|left| Phrase::ManageCardTableTrouble.fill(lang, &[&say::duration(lang, left)]));
    let tile = Tile::new(cx.text(Phrase::ManageCardTable), cx.count(table.cards));
    if table.cards == 0 {
        let why = trouble.unwrap_or_else(|| {
            cx.text(if table.kept {
                Phrase::ManageCardTableFills
            } else {
                Phrase::ManageCardTableByHand
            })
        });
        return tile.noted(why).meant(Tone::Bad);
    }
    if let Some(trouble) = trouble {
        return tile.noted(trouble).meant(Tone::Warn);
    }
    match table.age_secs {
        Some(age) => tile.noted(Phrase::ManageAgo.fill(lang, &[&say::duration(lang, age)])),
        None => tile,
    }
}

/// A chart of columns the gateway measured.
fn chart(
    cx: &Cx<'_>,
    id: &'static str,
    title: Phrase,
    scale: Scale,
    at: &[u64],
    series: Vec<(Phrase, Hue, &[Option<f64>])>,
) -> Block {
    let places = at
        .iter()
        .map(|at| {
            let at = i64::try_from(*at).unwrap_or(0);
            (cx.clock.moment(cx.lang, at), cx.clock.hour(at))
        })
        .collect::<Vec<_>>();
    let count = places.len();
    let clock = at
        .iter()
        .map(|at| cx.clock.of_day(i64::try_from(*at).unwrap_or(0)))
        .collect();
    Block::Plot(Plot {
        clock,
        id,
        title: cx.text(title),
        note: None,
        shape: Shape::Lines,
        scale,
        places,
        along: cx.text(Phrase::ManageWhen),
        series: series
            .into_iter()
            .map(|(name, hue, values)| {
                let mut values = values.to_vec();
                values.resize(count, None);
                Series {
                    name: cx.text(name),
                    hue,
                    values,
                }
            })
            .collect(),
        ..Plot::default()
    })
}

fn over_time(cx: &Cx<'_>, server: &Server) -> Vec<Block> {
    let ServerHistory {
        at,
        cpu,
        mem_used,
        disk_used,
        sockets,
        games,
        requests,
        errors,
        db_ms,
        db_ms_max,
    } = &server.history;
    let one = |id, title, scale, series| chart(cx, id, title, scale, at, series);
    vec![
        halves(
            one(
                "cpu",
                Phrase::ManageCpu,
                Scale::Share,
                vec![(Phrase::ManageCpu, Hue::One, cpu)],
            ),
            one(
                "memory",
                Phrase::ManageMemory,
                BYTES,
                vec![(Phrase::ManageMemory, Hue::One, mem_used)],
            ),
        ),
        halves(
            one(
                "people",
                Phrase::ManageCarried,
                Scale::Count,
                vec![
                    (Phrase::ManageConnections, Hue::One, sockets),
                    (Phrase::ManageRunningGames, Hue::Two, games),
                ],
            ),
            one(
                "database",
                Phrase::ManageDatabase,
                Scale::Millis,
                vec![
                    (Phrase::ManageMiddle, Hue::One, db_ms),
                    (Phrase::ManageSlowest, Hue::Two, db_ms_max),
                ],
            ),
        ),
        halves(
            one(
                "requests",
                Phrase::ManageRequests,
                Scale::Rate,
                vec![(Phrase::ManageRequests, Hue::One, requests)],
            ),
            one(
                "errors",
                Phrase::ManageFailedRequests,
                Scale::Count,
                vec![(Phrase::ManageFailedRequests, Hue::One, errors)],
            ),
        ),
        one(
            "disk",
            Phrase::ManageDisk,
            BYTES,
            vec![(Phrase::ManageDisk, Hue::One, disk_used)],
        ),
    ]
}

/// The last hour of a gateway that keeps no more.
fn last_hour(cx: &Cx<'_>, metrics: &Metrics) -> Vec<Block> {
    let newest = cx
        .desk
        .history
        .since()
        .map_or(cx.clock.now, |at| i64::try_from(at).unwrap_or(0));
    let step = 3600 / HOUR_PLACES as i64;
    let at: Vec<u64> = (0..HOUR_PLACES as i64)
        .map(|place| u64::try_from(newest - (HOUR_PLACES as i64 - 1 - place) * step).unwrap_or(0))
        .collect();
    // `bars` says shares of the most: turned back into what was measured.
    let measured = |column: Measured| -> Vec<Option<f64>> {
        let most = cx.desk.history.most(column);
        cx.desk
            .history
            .bars(column, HOUR_PLACES, metrics.keep, most)
            .into_iter()
            .map(|share| share.map(|share| f64::from(share) * most))
            .collect()
    };
    let one = |id, title: Phrase, scale, column| {
        chart(
            cx,
            id,
            title,
            scale,
            &at,
            vec![(title, Hue::One, &measured(column))],
        )
    };
    vec![
        halves(
            one("cpu", Phrase::ManageCpu, Scale::Share, Measured::Cpu),
            one("memory", Phrase::ManageMemory, BYTES, Measured::Memory),
        ),
        halves(
            one(
                "database",
                Phrase::ManageDatabase,
                Scale::Millis,
                Measured::Database,
            ),
            one(
                "answers",
                Phrase::ManageAnswer,
                Scale::Millis,
                Measured::Answer,
            ),
        ),
    ]
}

fn engines(cx: &Cx<'_>, server: &Server) -> Table {
    let lang = cx.lang;
    let rows = server
        .engines
        .iter()
        .map(|engine| {
            Row::new(
                engine.build.clone().unwrap_or_default(),
                vec![
                    engine.build.as_ref().map_or_else(
                        || Cell::text(cx.text(Phrase::ManageNotRecorded)),
                        Cell::text,
                    ),
                    Cell::count(lang, u64::from(engine.engines)),
                    if engine.current {
                        Cell::text(cx.text(Phrase::ManageCurrentBuild)).meant(Tone::Good)
                    } else {
                        Cell::text(cx.text(Phrase::ManageOlderBuild)).meant(Tone::Quiet)
                    },
                ],
            )
        })
        .collect();
    Table {
        id: "engines",
        title: Some(cx.text(Phrase::ManageEngines)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageBuild), 7.0),
            Column::number(cx.text(Phrase::ManageRunningGames), 6.0),
            Column::text(cx.text(Phrase::ManageState), 7.0),
        ],
        rows,
        per_page: 6,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNoEngine)),
        ..Table::default()
    }
}

fn hosts(cx: &Cx<'_>, agents: &[Agent]) -> Table {
    let lang = cx.lang;
    let rows = agents
        .iter()
        .map(|agent| {
            let memory = agent
                .mem_used
                .zip(agent.mem_total.filter(|total| *total > 0))
                .map(|(used, total)| used as f64 / total as f64);
            let busy =
                (agent.capacity > 0).then(|| f64::from(agent.games) / f64::from(agent.capacity));
            let name = if agent.local {
                cx.text(Phrase::ManageThisMachine)
            } else {
                agent.name.clone()
            };
            Row::new(
                agent.name.clone(),
                vec![
                    Cell::text(name),
                    Cell::ordered(
                        Phrase::ManageOfTotal.fill(
                            lang,
                            &[&agent.games.to_string(), &agent.capacity.to_string()],
                        ),
                        f64::from(agent.games),
                    )
                    .barred(busy.unwrap_or(0.0)),
                    Cell::share(lang, agent.cpu),
                    Cell::share(lang, memory),
                ],
            )
        })
        .collect();
    Table {
        id: "hosts",
        title: Some(cx.text(Phrase::ManageHosts)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageMachine), 8.0),
            Column::number(cx.text(Phrase::ManageGames), 7.0),
            Column::number(cx.text(Phrase::ManageCpu), 5.5),
            Column::number(cx.text(Phrase::ManageMemory), 6.0),
        ],
        rows,
        per_page: 6,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNoEngineHost)),
        ..Table::default()
    }
}
