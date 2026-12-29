//! The machine: how it is right now ([`health`]), what it carried over the last
//! hours and days ([`charts`]), its engines, and its [`database`] with the
//! backup.

use serde::Deserialize as _;
use serde::de::IntoDeserializer as _;
use serde::de::value::Error as ValueError;

use super::super::moments::{day_number, seconds};
use super::super::orders::{Intent, update_mode};
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::now::{engines as engines_busy, full, used};
use super::{
    Act, Block, Cell, Column, Control, Cx, Page, Phrase, Row, State, Table, Tile, Tone, Weight,
    halves,
};
use crate::manage::answers::{Agent, Metrics};
use crate::manage::machine::PlaceName;
use crate::manage::say;
use crate::manage::server::{
    CardTable, Part, Server, UpdateMode, UpdateStage, UpdateTrouble, Updates,
};

mod charts;
mod database;
mod health;

/// From where on somebody is told that the memory is full, and that a disk is.
const MEMORY_LIMIT: f64 = 0.9;
const DISK_LIMIT: f64 = 0.85;

/// Of when a figure is that was read at `read`, where that is longer than `fresh`
/// seconds before the gateway answered: by its clock alone.
fn aged(cx: &Cx<'_>, answered: &str, read: Option<&str>, fresh: i64) -> Option<String> {
    let (answered, read) = (seconds(answered)?, seconds(read?)?);
    let moment = || cx.clock.moment(cx.lang, read);
    (answered - read > fresh).then(|| Phrase::ManageUpdated.fill(cx.lang, &[&moment()]))
}

fn metrics<'a>(cx: &Cx<'a>) -> Option<&'a Metrics> {
    match cx.know(&Wanted::Metrics)? {
        Answered::Metrics(metrics) => Some(metrics),
        _ => None,
    }
}

/// What a part of the gateway is called; none for one this client does not
/// know.
pub(super) fn part_name(cx: &Cx<'_>, part: &str) -> Option<String> {
    Some(cx.text(match part {
        "agent" => Phrase::ManagePartAgent,
        "card-table" => Phrase::ManageCardTable,
        "ranked" => Phrase::ManagePartRanked,
        "central" => Phrase::ManagePartCentral,
        "address" => Phrase::ManagePartAddress,
        "who-comes-in" => Phrase::ManagePartDoor,
        "updates" => Phrase::ManageUpdates,
        _ => return None,
    }))
}

/// What a place the gateway keeps files in is called.
pub(super) fn place_name(cx: &Cx<'_>, place: &str) -> String {
    let place: Result<_, ValueError> = PlaceName::deserialize(place.into_deserializer());
    cx.text(health::named(place.unwrap_or_default()))
}

/// The last day in two charts, for the front page.
pub(super) fn a_day(cx: &Cx<'_>) -> Block {
    let server = match cx.at_gateway(Question::Server { hours: 24 }) {
        Ok(Answered::Server(server)) => server,
        Ok(_) => return Block::State(State::Loading),
        Err(state) => return Block::State(state),
    };
    let memory = metrics(cx).and_then(|metrics| metrics.host.mem_total);
    charts::front(cx, server, memory)
}

/// The database and its backup.
pub(super) fn database(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    database::database(cx, controls)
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
        let mut tiles = used(cx, metrics);
        tiles.extend(answers(cx, metrics));
        tiles.extend(carried(cx, metrics));
        let mut page = vec![Block::Tiles(tiles)];
        page.extend(charts::last_hour(cx, metrics));
        page.push(Block::Table(hosts(cx, agents)));
        return Ok(page);
    }
    controls.push(cx.choice_of_hours());
    let Answered::Server(server) = cx.at_gateway(Question::Server { hours: cx.hours() })? else {
        return Err(State::Loading);
    };
    // A gateway from before it said more of its machine has all of it in tiles.
    let machine = health::known(cx);
    let metrics = metrics(cx);
    let mut page = Vec::new();
    if let Some(machine) = machine {
        let cpu = metrics.and_then(|metrics| metrics.now.as_ref()?.cpu);
        page.push(health::right_now(cx, machine, cpu));
    }
    if let Some(metrics) = metrics {
        let mut tiles = Vec::new();
        if machine.is_none() {
            tiles.extend(used(cx, metrics));
            tiles.extend(answers(cx, metrics));
        }
        tiles.extend(carried(cx, metrics));
        tiles.extend(kept(cx, server, machine.is_none()));
        tiles.push(engines_busy(cx, agents));
        page.push(Block::Tiles(tiles));
    }
    if let Some(updates) = &server.updates {
        update_controls(cx, updates, controls);
        page.extend(not_taken(cx, updates));
    }
    if !server.parts.is_empty() {
        page.push(Block::Table(parts(cx, &server.parts)));
    }
    let Some(machine) = machine else {
        page.extend(charts::over_a_day(cx, server));
        page.push(halves(
            Block::Table(engines(cx, server)),
            Block::Table(hosts(cx, agents)),
        ));
        return Ok(page);
    };
    let memory = machine.memory.map(|memory| memory.total);
    page.extend(charts::over_time(cx, server, memory));
    if let Some(since) = server.kept_since.as_deref().and_then(day_number) {
        let since = cx.clock.day(cx.lang, since);
        page.push(Block::Note(
            Phrase::ManageMeasuredSince.fill(cx.lang, &[&since]),
            Tone::Quiet,
        ));
    }
    page.push(Block::Table(health::engines(cx, &machine.engines)));
    page.push(halves(
        Block::Table(health::places(cx, machine)),
        Block::Table(hosts(cx, agents)),
    ));
    page.push(health::about(cx, machine));
    Ok(page)
}

/// How fast the database answers, and its size.
fn answers(cx: &Cx<'_>, metrics: &Metrics) -> Option<Tile> {
    let sample = metrics.now.as_ref()?;
    Some(
        Tile::new(
            cx.text(Phrase::ManageDatabase),
            say::or_unknown(cx.lang, sample.db_ms, say::millis),
        )
        .noted(format!(
            "{}: {}",
            cx.text(Phrase::ManageDatabaseSize),
            say::or_unknown(cx.lang, metrics.host.db_size, say::bytes)
        )),
    )
}

/// What the gateway carries right now.
fn carried(cx: &Cx<'_>, metrics: &Metrics) -> Vec<Tile> {
    let lang = cx.lang;
    let mut tiles = Vec::new();
    if let Some(sample) = &metrics.now {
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
    tiles
}

/// What went wrong, what is kept up to date, and since when the gateway runs;
/// the backup too where no page of the database has it.
fn kept(cx: &Cx<'_>, server: &Server, with_backup: bool) -> Vec<Tile> {
    let lang = cx.lang;
    let errors = server.errors;
    let worst = if errors.last_5m > 0 {
        Tone::Bad
    } else if errors.last_hour > 0 {
        Tone::Warn
    } else {
        Tone::Plain
    };
    let mut tiles = vec![
        Tile::new(
            cx.text(Phrase::ManageFailedRequests),
            cx.count(errors.last_hour),
        )
        .noted(Phrase::ManageErrorsIn.fill(
            lang,
            &[&cx.count(errors.last_5m), &cx.count(errors.last_24h)],
        ))
        .meant(worst),
    ];
    tiles.extend(server.card_table.map(|table| card_table(cx, table)));
    tiles.extend(server.updates.as_ref().map(|of| updates(cx, of)));
    if with_backup {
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
    }
    if let Some(at) = seconds(&server.started_at) {
        tiles.push(
            Tile::new(
                cx.text(Phrase::ManageUptime),
                say::duration(lang, cx.clock.since(at)),
            )
            .noted(cx.clock.moment(lang, at)),
        );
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

/// What becomes of a newer version, and whether there is one.
fn updates(cx: &Cx<'_>, updates: &Updates) -> Tile {
    let lang = cx.lang;
    let tile = Tile::new(
        cx.text(Phrase::ManageUpdates),
        cx.text(update_mode(updates.mode)),
    );
    // What nobody known signed is no version that is out.
    let out = updates.available.as_ref();
    if let Some(version) = out.filter(|_| updates.trouble != Some(UpdateTrouble::Unsigned)) {
        let (said, tone) = match updates.stage {
            UpdateStage::Asks => (Phrase::ManageUpdateAsks, Tone::Warn),
            UpdateStage::Ready => (Phrase::ManageUpdateReady, Tone::Plain),
            UpdateStage::Idle => (Phrase::ManageUpdateOut, Tone::Plain),
        };
        let latest = updates.installs_at.as_deref().and_then(seconds);
        let said = match latest.filter(|_| updates.stage == UpdateStage::Ready) {
            Some(at) => {
                Phrase::ManageUpdateReadyUntil.fill(lang, &[version, &cx.clock.moment(lang, at)])
            }
            None => said.fill(lang, &[version]),
        };
        return tile.noted(said).meant(tone);
    }
    if updates.mode == UpdateMode::Install && !updates.package {
        return tile.noted(cx.text(Phrase::ManageUpdatesOwnBuild));
    }
    match updates.looked_at.as_deref().and_then(seconds) {
        Some(at) => {
            tile.noted(Phrase::ManageAgo.fill(lang, &[&say::duration(lang, cx.clock.since(at))]))
        }
        None => tile.noted(updates.installed.clone()),
    }
}

/// Why a newer version is not taken, and whether that asks anything of the
/// reader.
fn not_taken(cx: &Cx<'_>, updates: &Updates) -> Option<Block> {
    let (said, tone) = match updates.trouble? {
        UpdateTrouble::Program => (Phrase::ManageUpdateNeedsProgram, Tone::Warn),
        UpdateTrouble::Unsigned => (Phrase::ManageUpdateUnsigned, Tone::Quiet),
        UpdateTrouble::Other => return None,
    };
    let version = updates.available.as_ref()?;
    Some(Block::Note(said.fill(cx.lang, &[version]), tone))
}

/// The switch, and the yes where a version waits for one.
fn update_controls(cx: &Cx<'_>, updates: &Updates, controls: &mut Vec<Control>) {
    if updates.stage == UpdateStage::Asks
        && let Some(version) = &updates.available
    {
        controls.push(
            Control::press(
                Phrase::ManageUpdateAsks.fill(cx.lang, &[version]),
                Act::Ask(Intent::UpdateYes {
                    version: version.clone(),
                }),
            )
            .weighing(Weight::First),
        );
    }
    controls.push(
        Control::press(
            cx.text(Phrase::ManageUpdates),
            Act::Ask(Intent::Updates { mode: updates.mode }),
        )
        .unless(updates.locked.then(|| cx.text(Phrase::ManageUpdatesLocked))),
    );
}

/// The gateway's parts, each with where it comes from and what to do about it.
/// Those two are the gateway's own sentences, as its log has them; a part or
/// a state this client has no word for is shown by the gateway's.
fn parts(cx: &Cx<'_>, parts: &[Part]) -> Table {
    let rows = parts
        .iter()
        .map(|part| {
            let name = part_name(cx, &part.part).unwrap_or_else(|| part.part.clone());
            let (state, tone) = match part.state.as_str() {
                "starting" => (cx.text(Phrase::ManagePartStarting), Tone::Warn),
                "running" => (cx.text(Phrase::ManagePartRunning), Tone::Good),
                "missing" => (cx.text(Phrase::ManagePartMissing), Tone::Bad),
                "off" => (cx.text(Phrase::ManagePartOff), Tone::Quiet),
                "yours" => (cx.text(Phrase::ManagePartYours), Tone::Plain),
                other => (other.to_owned(), Tone::Plain),
            };
            let more = [Some(&part.source), part.say.as_ref()]
                .into_iter()
                .flatten()
                .filter(|text| !text.is_empty())
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" · ");
            Row::new(
                part.part.clone(),
                vec![
                    Cell::text(name),
                    Cell::text(state).meant(tone),
                    Cell::text(more),
                ],
            )
        })
        .collect();
    Table {
        id: "parts",
        title: Some(cx.text(Phrase::ManageParts)),
        columns: vec![
            Column::text(cx.text(Phrase::ManagePart), 8.0),
            Column::text(cx.text(Phrase::ManageState), 5.0),
            Column::text(cx.text(Phrase::ManagePartFrom), 16.0).growing(3.0),
        ],
        rows,
        per_page: 12,
        ..Table::default()
    }
}

/// The engines by their build, where the gateway does not name them one by one.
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
