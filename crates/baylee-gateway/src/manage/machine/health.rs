//! The machine right now: `GET /manage/machine`. What cannot be read here is
//! absent rather than nought: a virtual machine has no sensor, a container sees
//! no restart that is due, and outside Linux there is no `/proc`.

use std::collections::HashMap;

use axum::Router;
use axum::extract::State;
use axum::response::Json;
use axum::routing::get;
use serde::Serialize;
use time::OffsetDateTime;

use super::moment;
use crate::Shared;
use crate::blocks::iso;
use crate::metrics::certificate::Verdict;
use crate::metrics::places::{Disk, Place};
use crate::metrics::sensors::Temperature;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/machine", get(machine))
}

/// `GET /manage/machine`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageMachine {
    /// @description This gateway's clock when it answered.
    /// @openapi format: date-time
    at: String,
    /// @description The operating system (`linux`, `macos`, …).
    platform: &'static str,
    /// @description How long the machine has run, in seconds.
    uptime_secs: Option<u64>,
    /// @description Whether the machine waits for a restart, for a new kernel
    /// or library; `null` where that cannot be told.
    restart_due: Option<bool>,
    /// @description How busy each core was over the last seconds, 0 to 1.
    cores: Vec<f64>,
    /// @description The 1-, 5- and 15-minute load averages.
    /// @openapi minItems: 3
    /// @openapi maxItems: 3
    load: Option<[f64; 3]>,
    /// @description The machine's memory.
    memory: Option<MemoryNow>,
    /// @description What the container this gateway runs in may use; `null`
    /// where it runs in none.
    container: Option<ContainerNow>,
    /// @description The machine's sensors, by name; none in most virtual
    /// machines.
    temperatures: Vec<Temperature>,
    /// @description When `temperatures` and `restart_due` were read, which is
    /// once a minute as long as the machine answers.
    /// @openapi format: date-time
    sensors_at: Option<String>,
    /// @description The disks this gateway keeps files on, each once.
    disks: Vec<Disk>,
    /// @description When they were read, which is once a minute as long as every
    /// one of them answers.
    /// @openapi format: date-time
    disks_at: Option<String>,
    /// @description How much lies in each place it keeps them in.
    places: Vec<PlaceNow>,
    /// @description When that was counted, which is once an hour.
    /// @openapi format: date-time
    counted_at: Option<String>,
    /// @description Whether this gateway was told an `https` address of its own
    /// (`BAYLEE_PUBLIC_URL`).
    address: bool,
    /// @description What a client meets there, looked at once a day; `null`
    /// without an address and before the first look.
    certificate: Option<CertificateNow>,
    /// @description The engines that run a game, the one with the most memory
    /// first.
    engines: Vec<EngineNow>,
}

/// Memory, in bytes.
/// @openapi
#[derive(Serialize)]
pub(crate) struct MemoryNow {
    /// @description How much there is.
    total: u64,
    /// @description Of it in use by programs.
    used: u64,
    /// @description Files held in it, which go when a program needs the room.
    cached: u64,
    /// @description The swap space there is.
    swap_total: u64,
    /// @description Of it in use.
    swap_used: u64,
}

/// A container's limits.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ContainerNow {
    /// @description The most memory it may use, in bytes; `null` for no limit.
    mem_most: Option<u64>,
    /// @description What it uses.
    mem_used: u64,
    /// @description How many cores' worth of time it may use; `null` for no
    /// limit.
    cores: Option<f64>,
}

/// A place files are kept in.
/// @openapi
#[derive(Serialize)]
pub(crate) struct PlaceNow {
    /// @description Which: `state`, `packages`, `pictures` or `art`.
    /// @openapi type: string
    place: Place,
    /// @description How much lies there, in bytes.
    bytes: u64,
    /// @description In how many files.
    files: u64,
    /// @description Whether all were counted; otherwise there is at least so
    /// much.
    whole: bool,
}

/// A certificate.
/// @openapi
#[derive(Serialize)]
pub(crate) struct CertificateNow {
    /// @description What a client makes of it: `good`, `over` (it has ended),
    /// `name` (it is for another name), `refused` (nobody a client trusts vouches
    /// for it) or `unreachable` (nobody answered with TLS).
    /// @openapi type: string
    verdict: Verdict,
    /// @description When it ends, or the first of those it leans on.
    /// @openapi format: date-time
    until: Option<String>,
    /// @description When it was looked at.
    /// @openapi format: date-time
    at: Option<String>,
}

/// An engine and its game.
/// @openapi
#[derive(Serialize)]
pub(crate) struct EngineNow {
    /// @description The game it runs, as `GET /manage/live` names it.
    game_id: String,
    /// @description Its build, as it names itself.
    build: Option<String>,
    /// @description Whether that is this gateway's own.
    current: bool,
    /// @description Whether it runs on the gateway's machine.
    here: bool,
    /// @description The cores it used over the last seconds.
    cpu: Option<f64>,
    /// @description Its memory, in bytes.
    memory: Option<u64>,
    /// @description Since when its game is played.
    /// @openapi format: date-time
    since: Option<String>,
}

/// The engines attached to a game, with what was measured of them last.
fn engines(state: &Shared) -> Vec<EngineNow> {
    let measured: HashMap<String, (Option<f32>, u64)> = state
        .metrics
        .engines()
        .into_iter()
        .map(|engine| (engine.game_id, (engine.cpu, engine.rss)))
        .collect();
    let own = baylee_build::short();
    let mut engines: Vec<EngineNow> = {
        let lobby = state.lobby.lock();
        lobby
            .running()
            .filter(|game| game.engine.is_some())
            .map(|game| {
                let build = game.execution.as_ref().map(|of| of.build.clone());
                let of = measured.get(&game.id);
                EngineNow {
                    game_id: game.id.clone(),
                    current: build.as_deref() == Some(&*own),
                    build,
                    here: game.engine_local,
                    cpu: of.and_then(|(cpu, _)| *cpu).map(f64::from),
                    memory: of.map(|(_, memory)| *memory),
                    since: game.started_at.and_then(moment),
                }
            })
            .collect()
    };
    engines.sort_by(|a, b| {
        b.memory
            .cmp(&a.memory)
            .then_with(|| a.game_id.cmp(&b.game_id))
    });
    engines
}

/// `GET /manage/machine`: the machine as it is.
///
/// @route GET /manage/machine
/// @scope public
/// @operation-id `manage_machine`
/// @summary A gateway's machine right now, for its administrator
/// @description Each core, memory with what it holds, a container's limits,
/// temperatures, the disks the gateway keeps files on and what lies there, its
/// certificate, and the engine of every running game. What this machine does not
/// say is `null` or an empty list, and what it said a while ago has its time
/// beside it. Paths are not told, only what a place is for.
/// A read is not logged.
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn machine(State(state): State<Shared>) -> Json<ManageMachine> {
    let machine = state.metrics.machine();
    let (platform, load, uptime_secs) = state.metrics.host();
    let held = machine.held.unwrap_or_default();
    Json(ManageMachine {
        at: iso(OffsetDateTime::now_utc()),
        platform,
        uptime_secs,
        restart_due: machine.restart_due,
        cores: machine.cores,
        load,
        memory: state.metrics.memory().map(|(total, used)| MemoryNow {
            total,
            used,
            cached: held.cached,
            swap_total: held.swap_total,
            swap_used: held.swap_used,
        }),
        container: machine.container.map(|of| ContainerNow {
            mem_most: of.mem_most,
            mem_used: of.mem_used,
            cores: of.cores,
        }),
        temperatures: machine.temperatures,
        sensors_at: machine.sensors_at.and_then(moment),
        disks: machine.disks,
        disks_at: machine.disks_at.and_then(moment),
        places: machine
            .sizes
            .into_iter()
            .map(|(place, size)| PlaceNow {
                place,
                bytes: size.bytes,
                files: size.files,
                whole: size.whole,
            })
            .collect(),
        counted_at: machine.counted_at.and_then(moment),
        address: machine.address,
        certificate: machine.certificate.map(|of| CertificateNow {
            verdict: of.verdict,
            until: of.until.and_then(moment),
            at: moment(of.at),
        }),
        engines: engines(&state),
    })
}
