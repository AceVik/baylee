//! The machine right now: its cores, what is full and how full, its engines and
//! what lies on its disks.

use super::super::super::moments::seconds;
use super::super::super::sheet::{Cores, Gauge};
use super::super::super::{Answered, Question, Wanted};
use super::super::{Act, Block, Cell, Column, Cx, Detail, Fact, Phrase, Row, Table, Tone, halves};
use super::{DISK_LIMIT, MEMORY_LIMIT, aged};
use crate::manage::machine::{Certificate, Engine, Machine, PlaceName, Verdict};
use crate::manage::{GameSort, game_rows, say};

/// An engine that uses more memory than this is looked at.
const HEAVY_ENGINE: u64 = 1 << 30;
/// A certificate that ends within so many days is looked at.
const CERTIFICATE_SOON: i64 = 14;

/// From which age on it is said of when the sensors and the disks are, which are
/// read every minute, and the certificate, which is looked at every day.
const OLD: i64 = 5 * 60;
const OLD_CERTIFICATE: i64 = 2 * 86_400;

/// What the gateway says of its machine; none from one before the question.
pub(super) fn known<'a>(cx: &Cx<'a>) -> Option<&'a Machine> {
    match cx.know(&Wanted::Gateway(Question::Machine))? {
        Answered::Machine(machine) => Some(machine),
        _ => None,
    }
}

/// The cores beside what fills up.
pub(super) fn right_now(cx: &Cx<'_>, machine: &Machine, cpu: Option<f64>) -> Block {
    halves(
        Block::Cores(cores(cx, machine, cpu)),
        Block::Gauges(gauges(cx, machine)),
    )
}

fn cores(cx: &Cx<'_>, machine: &Machine, cpu: Option<f64>) -> Cores {
    let lang = cx.lang;
    let load = machine.load.map(|load| {
        let load = load.map(|load| say::number(lang, load)).join(" · ");
        Phrase::ManageLoad.fill(lang, &[&load])
    });
    let old = aged(cx, &machine.at, machine.sensors_at.as_deref(), OLD);
    let (warmth, hot) = match machine.warmest() {
        Some((warmest, hot)) => (Some(dated(degrees(cx, warmest.celsius), old)), hot),
        None => (None, false),
    };
    let note: Vec<String> = [load, warmth].into_iter().flatten().collect();
    Cores {
        label: Phrase::ManageCores.fill(lang, &[&machine.cores.len().to_string()]),
        value: say::or_unknown(lang, cpu, say::percent),
        shares: machine
            .cores
            .iter()
            .map(|share| share.clamp(0.0, 1.0) as f32)
            .collect(),
        note: (!note.is_empty()).then(|| note.join(" · ")),
        tone: if hot {
            Tone::Bad
        } else {
            super::super::now::full(cpu)
        },
    }
}

/// `said`, and of when it is where that is a while ago.
fn dated(said: String, old: Option<String>) -> String {
    match old {
        Some(old) => format!("{said} · {old}"),
        None => said,
    }
}

fn degrees(cx: &Cx<'_>, celsius: f64) -> String {
    Phrase::ManageDegrees.fill(cx.lang, &[&format!("{celsius:.0}")])
}

/// So much of so much, and from where on it is too much.
#[expect(clippy::cast_precision_loss, reason = "a share of bytes")]
fn gauge(cx: &Cx<'_>, label: String, used: u64, total: u64, limit: Option<f64>) -> Gauge {
    let share = (total > 0).then_some(used as f64 / total as f64);
    let tone = match (share, limit) {
        (Some(share), Some(limit)) if share >= limit.max(0.95) => Tone::Bad,
        (Some(share), Some(limit)) if share >= limit => Tone::Warn,
        _ => Tone::Plain,
    };
    Gauge {
        label,
        value: say::or_unknown(cx.lang, share, say::percent),
        share: share.map(|share| share.clamp(0.0, 1.0) as f32),
        limit: limit.map(|limit| limit as f32),
        note: Some(Phrase::ManageOfTotal.fill(
            cx.lang,
            &[&say::bytes(cx.lang, used), &say::bytes(cx.lang, total)],
        )),
        tone,
    }
}

fn gauges(cx: &Cx<'_>, machine: &Machine) -> Vec<Gauge> {
    let mut gauges = Vec::new();
    if let Some(memory) = machine.memory {
        let mut of = gauge(
            cx,
            cx.text(Phrase::ManageMemory),
            memory.used,
            memory.total,
            Some(MEMORY_LIMIT),
        );
        if memory.cached > 0 {
            let files = Phrase::ManageCached.fill(cx.lang, &[&say::bytes(cx.lang, memory.cached)]);
            of.note = of.note.map(|note| format!("{note} · {files}"));
        }
        gauges.push(of);
        if memory.swap_total > 0 {
            let label = cx.text(Phrase::ManageSwap);
            gauges.push(gauge(cx, label, memory.swap_used, memory.swap_total, None));
        }
    }
    if let Some(container) = machine.container
        && let Some(most) = container.mem_most
    {
        let label = cx.text(Phrase::ManageContainer);
        gauges.push(gauge(
            cx,
            label,
            container.mem_used,
            most,
            Some(MEMORY_LIMIT),
        ));
    }
    let old = aged(cx, &machine.at, machine.disks_at.as_deref(), OLD);
    for disk in &machine.disks {
        let places: Vec<&str> = disk
            .places
            .iter()
            .map(|place| named(*place).text(cx.lang))
            .collect();
        let label = Phrase::ManageDiskOf.fill(cx.lang, &[&places.join(", ")]);
        let mut of = gauge(cx, label, disk.used, disk.total, Some(DISK_LIMIT));
        of.note = of.note.map(|note| dated(note, old.clone()));
        gauges.push(of);
    }
    gauges
}

pub(super) const fn named(place: PlaceName) -> Phrase {
    match place {
        PlaceName::System => Phrase::ManagePlaceSystem,
        PlaceName::State => Phrase::ManagePlaceState,
        PlaceName::Packages => Phrase::ManagePlacePackages,
        PlaceName::Pictures => Phrase::ManagePlacePictures,
        PlaceName::Art => Phrase::ManagePlaceArt,
        PlaceName::Other => Phrase::ManageOtherEnd,
    }
}

/// What is known of the machine beside its figures.
pub(super) fn about(cx: &Cx<'_>, machine: &Machine) -> Block {
    let lang = cx.lang;
    let old = aged(cx, &machine.at, machine.sensors_at.as_deref(), OLD);
    let mut facts = vec![certificate(cx, machine)];
    facts.extend(machine.restart_due.map(|due| {
        let (said, tone) = if due {
            (Phrase::ManageRestartDue, Tone::Warn)
        } else {
            (Phrase::ManageRestartNotDue, Tone::Plain)
        };
        let said = dated(cx.text(said), old.clone());
        Fact::new(cx.text(Phrase::ManageMachineRestart), said).meant(tone)
    }));
    facts.extend(machine.uptime_secs.map(|secs| {
        Fact::new(
            cx.text(Phrase::ManageMachineUptime),
            say::duration(lang, secs),
        )
    }));
    facts.push(Fact::new(
        cx.text(Phrase::ManageSystem),
        machine.platform.clone(),
    ));
    facts.extend(
        machine
            .container
            .and_then(|container| container.cores)
            .map(|cores| {
                Fact::new(
                    cx.text(Phrase::ManageContainerCores),
                    say::number(lang, cores),
                )
            }),
    );
    if machine.temperatures.is_empty() {
        facts.push(
            Fact::new(
                cx.text(Phrase::ManageTemperature),
                cx.text(Phrase::ManageNoSensor),
            )
            .meant(Tone::Quiet),
        );
    }
    facts.extend(machine.temperatures.iter().map(|of| {
        let hot = of.most.is_some_and(|most| of.celsius >= most);
        let tone = if hot { Tone::Bad } else { Tone::Plain };
        let said = dated(degrees(cx, of.celsius), old.clone());
        Fact::new(of.what.clone(), said).meant(tone)
    }));
    Block::Facts(facts)
}

/// Until when the gateway's certificate holds, in words and how grave that is.
fn certificate(cx: &Cx<'_>, machine: &Machine) -> Fact {
    let name = cx.text(Phrase::ManageCertificate);
    let Some(of) = &machine.certificate else {
        let why = if machine.address {
            Phrase::ManageCertificateSoon
        } else {
            Phrase::ManageCertificateNone
        };
        return Fact::new(name, cx.text(why)).meant(Tone::Quiet);
    };
    let (said, tone) = holds(cx, of);
    let old = aged(cx, &machine.at, of.at.as_deref(), OLD_CERTIFICATE);
    Fact::new(name, dated(said, old)).meant(tone)
}

fn holds(cx: &Cx<'_>, of: &Certificate) -> (String, Tone) {
    let until = of.until.as_deref().and_then(seconds);
    match of.verdict {
        Verdict::Good => {
            let Some(until) = until else {
                return (cx.text(Phrase::ManageCertificateGood), Tone::Good);
            };
            let days = (until - cx.clock.now).div_euclid(86_400).max(0);
            let count = usize::try_from(days).unwrap_or(usize::MAX);
            let said = format!(
                "{} · {}",
                Phrase::ManagePeriod.fill_count(cx.lang, count, &[&days.to_string()]),
                Phrase::ManageUntil.fill(cx.lang, &[&cx.clock.moment(cx.lang, until)])
            );
            let tone = if days < CERTIFICATE_SOON {
                Tone::Warn
            } else {
                Tone::Plain
            };
            (said, tone)
        }
        Verdict::Over => (cx.text(Phrase::ManageCertificateOver), Tone::Bad),
        Verdict::Name => (cx.text(Phrase::ManageCertificateName), Tone::Bad),
        Verdict::Refused => (cx.text(Phrase::ManageCertificateRefused), Tone::Bad),
        Verdict::Unreachable => (cx.text(Phrase::ManageCertificateNobody), Tone::Warn),
    }
}

/// How much lies in each place.
pub(super) fn places(cx: &Cx<'_>, machine: &Machine) -> Table {
    let lang = cx.lang;
    let all: u64 = machine.places.iter().map(|place| place.bytes).sum();
    let mut places = machine.places.clone();
    places.sort_by_key(|place| std::cmp::Reverse(place.bytes));
    let rows = places
        .iter()
        .map(|place| {
            let name = named(place.place).text(lang);
            let least = |text: String| {
                if place.whole {
                    text
                } else {
                    Phrase::ManageAtLeast.fill(lang, &[&text])
                }
            };
            let size = Cell::number(least(say::bytes(lang, place.bytes)), place.bytes as f64);
            let files = Cell::number(least(lang.grouped(place.files)), place.files as f64);
            let share = if all == 0 {
                0.0
            } else {
                place.bytes as f64 / all as f64
            };
            Row::new(name, vec![Cell::text(name), size.barred(share), files])
        })
        .collect();
    Table {
        id: "places",
        title: Some(cx.text(Phrase::ManageFillsDisk)),
        note: machine
            .counted_at
            .as_deref()
            .map(|at| Phrase::ManageCountedAt.fill(lang, &[&cx.clock.said(lang, at)])),
        columns: vec![
            Column::text(cx.text(Phrase::ManagePlace), 8.0),
            Column::number(cx.text(Phrase::ManageSize), 7.0),
            Column::number(cx.text(Phrase::ManageFiles), 6.0),
        ],
        rows,
        per_page: 6,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    }
}

/// Every engine with its game. A row opens the game's page.
pub(super) fn engines(cx: &Cx<'_>, engines: &[Engine]) -> Table {
    let lang = cx.lang;
    let games = match cx.know(&Wanted::Live) {
        Some(Answered::Live(live)) => game_rows(live, None, "", GameSort::Newest),
        _ => Vec::new(),
    };
    let rows = engines
        .iter()
        .map(|engine| {
            let game = games.iter().find(|game| game.id == engine.game_id);
            let since = engine
                .since
                .as_deref()
                .and_then(seconds)
                .map(|at| cx.clock.since(at));
            let heavy = engine.memory.is_some_and(|memory| memory > HEAVY_ENGINE);
            let cells = vec![
                Cell::text(game.map_or_else(|| engine.game_id.clone(), |game| game.name.clone())),
                game.map_or_else(
                    || Cell::unknown(lang),
                    |game| Cell::text(say::kind(lang, game.kind)),
                ),
                match &engine.build {
                    Some(build) => Cell::text(build).meant(if engine.current {
                        Tone::Plain
                    } else {
                        Tone::Quiet
                    }),
                    None => Cell::unknown(lang),
                },
                engine.cpu.map_or_else(
                    || Cell::unknown(lang),
                    |cpu| Cell::number(say::percent(lang, cpu), cpu),
                ),
                engine
                    .memory
                    .map_or_else(
                        || Cell::unknown(lang),
                        |memory| Cell::number(say::bytes(lang, memory), memory as f64),
                    )
                    .meant(if heavy { Tone::Warn } else { Tone::Plain }),
                Cell::length(lang, since),
            ];
            let row = Row::new(engine.game_id.clone(), cells);
            match game {
                Some(game) => row.opening(Act::Open(Detail::Table(game.id.clone()))),
                None => row,
            }
        })
        .collect();
    Table {
        id: "engines",
        title: Some(cx.text(Phrase::ManageEngines)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageTable), 12.0),
            Column::text(cx.text(Phrase::ManageKind), 8.0)
                .growing(0.4)
                .spare(3),
            Column::text(cx.text(Phrase::ManageBuild), 6.0)
                .growing(0.4)
                .spare(1),
            Column::number(cx.text(Phrase::ManageCpu), 5.0).spare(2),
            Column::number(cx.text(Phrase::ManageMemory), 6.0),
            Column::number(cx.text(Phrase::ManageSince), 6.0),
        ],
        rows,
        per_page: 10,
        empty: Some(cx.text(Phrase::ManageNoEngine)),
        ..Table::default()
    }
}
