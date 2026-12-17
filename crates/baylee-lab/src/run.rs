//! Playing a job: deals on worker threads, the tables of a deal one after
//! another, a manifest line per table.

use crate::api::{Gateway, Opened, Status, Ticket};
use crate::job::{Job, Kind, Mcp, Pilot};
use crate::pilot::{Pilots, Vars, controller_log_path, log_path};
use crate::schedule::{self, TablePlan};
use crate::summary::TableResult;
use anyhow::{Context as _, Result, anyhow, bail};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// How often `start` is tried while the chairs are not ready.
const START_EVERY: Duration = Duration::from_secs(2);
/// How long the chairs have to say ready.
const START_FOR: Duration = Duration::from_secs(180);
/// How long an MCP seat worker has to say it listens.
const WORKER_READY: Duration = Duration::from_secs(30);
/// How often a table is looked at.
const POLL_EVERY: Duration = Duration::from_secs(3);
/// How long a table may take.
const PLAY_FOR: Duration = Duration::from_hours(6);
/// How long pilots have to leave by themselves once the table is over.
const GRACE: Duration = Duration::from_secs(10);
/// Failed looks in a row that give a table up.
const POLL_FAILURES: u32 = 10;

/// The gateway refused the session itself: no later table will fare better.
#[derive(Debug)]
struct Refused(u16);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the gateway refused the session ({})", self.0)
    }
}

impl std::error::Error for Refused {}

/// What a run shares between its workers.
struct Ctx<'a> {
    job: &'a Job,
    gateway: &'a Gateway,
    decks: &'a BTreeMap<String, Value>,
    out_dir: PathBuf,
    run_id: String,
    manifest: Mutex<std::fs::File>,
    results: Mutex<Vec<TableResult>>,
    next: AtomicU32,
    stop: AtomicBool,
}

/// What a run came to: every table it recorded, and the error that stopped
/// it early, if any.
pub struct Outcome {
    /// The recorded tables.
    pub results: Vec<TableResult>,
    /// The error that stopped the run.
    pub error: Option<anyhow::Error>,
}

#[derive(Serialize)]
struct SeatLine<'a> {
    seat: usize,
    pilot: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effort: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    level: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool: Option<&'a str>,
    deck: &'a str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    exited_early: bool,
}

#[derive(Serialize)]
struct Line<'a> {
    job: &'a str,
    tag: &'a str,
    deal: u32,
    table: usize,
    game_id: Option<&'a str>,
    mirror_of: Option<&'a str>,
    format: &'a str,
    seed: Option<&'a str>,
    seats: Vec<SeatLine<'a>>,
    state: &'a str,
    winners: Option<&'a [u32]>,
    turn: Option<u32>,
    reason: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    abort: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    void: Option<&'a str>,
}

/// A table as played, before the deal's seeds are known.
struct Played {
    plan: TablePlan,
    game_id: Option<String>,
    mirror_of: Option<String>,
    status: Option<Status>,
    abort: Option<String>,
    /// Pilot children that exited before the table ended: chair, code.
    early: Vec<(usize, Option<i32>)>,
    /// The session itself was refused.
    fatal: bool,
}

/// Play every deal of `job`, appending to the manifest at `out`.
///
/// # Errors
/// When the decks or the manifest cannot be opened; a failure while playing
/// is in the [`Outcome`], after the tables that were recorded.
pub fn run(job: &Job, gateway: &Gateway, out: &Path) -> Result<Outcome> {
    let decks = crate::deck::load_all(job.seats.iter().flat_map(|s| s.decks.iter()), |p| {
        job.deck_file(p)
    })?;
    let out_dir = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    std::fs::create_dir_all(&out_dir).with_context(|| format!("creating {}", out_dir.display()))?;
    let manifest = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(out)
        .with_context(|| format!("opening {}", out.display()))?;
    let ctx = Ctx {
        job,
        gateway,
        decks: &decks,
        out_dir,
        run_id: uuid::Uuid::now_v7().to_string(),
        manifest: Mutex::new(manifest),
        results: Mutex::new(Vec::new()),
        next: AtomicU32::new(0),
        stop: AtomicBool::new(false),
    };
    eprintln!("job {}: {} deals of {}", ctx.run_id, job.deals, job.tag);
    let mut error = None;
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..job.parallel.min(job.deals as usize))
            .map(|_| scope.spawn(|| worker(&ctx)))
            .collect();
        for worker in workers {
            match worker.join() {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    error.get_or_insert(e);
                }
                Err(_) => {
                    error.get_or_insert_with(|| anyhow!("a worker panicked"));
                }
            }
        }
    });
    let mut results = ctx
        .results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    results.sort_by_key(|r| (r.deal, r.table));
    Ok(Outcome { results, error })
}

fn worker(ctx: &Ctx<'_>) -> Result<()> {
    while !ctx.stop.load(Ordering::Relaxed) {
        let deal = ctx.next.fetch_add(1, Ordering::Relaxed);
        if deal >= ctx.job.deals {
            break;
        }
        if let Err(e) = play_deal(ctx, deal) {
            ctx.stop.store(true, Ordering::Relaxed);
            return Err(e.context(format!("deal {deal}")));
        }
    }
    Ok(())
}

fn play_deal(ctx: &Ctx<'_>, deal: u32) -> Result<()> {
    let mut first: Option<String> = None;
    let mut fatal = false;
    let mut played = Vec::new();
    for plan in schedule::deal(ctx.job, deal) {
        let mirror_of = (plan.table > 0).then(|| first.clone()).flatten();
        let mut table = if plan.table > 0 && (mirror_of.is_none() || fatal) {
            Played {
                plan,
                game_id: None,
                mirror_of: None,
                status: None,
                abort: Some("the deal's first table did not end".to_owned()),
                early: Vec::new(),
                fatal: false,
            }
        } else {
            play_table(ctx, plan, mirror_of)
        };
        fatal |= table.fatal;
        if table.plan.table == 0
            && table.abort.is_none()
            && table.status.as_ref().is_some_and(|s| s.state == "over")
        {
            first.clone_from(&table.game_id);
        }
        // A table that failed to open has no game to mirror.
        if table.game_id.is_none() && table.abort.is_none() {
            table.abort = Some("the table did not open".to_owned());
        }
        played.push(table);
    }
    // Every table of the deal has ended: the seed is told now.
    for table in &mut played {
        if let Some(id) = &table.game_id
            && let Ok(status) = gateway_status(ctx.gateway, id)
        {
            if status.finished() {
                table.status = Some(status);
            } else if let Some(known) = &mut table.status {
                known.seed = status.seed;
            }
        }
    }
    for table in &played {
        record(ctx, table)?;
    }
    if played.iter().any(|t| t.fatal) {
        bail!("the gateway refused the session; the run stops");
    }
    Ok(())
}

fn gateway_status(gateway: &Gateway, id: &str) -> Result<Status> {
    gateway.get(&format!("/lab/tables/{id}"))?.json()
}

fn table_body(ctx: &Ctx<'_>, plan: &TablePlan, mirror_of: Option<&str>) -> Value {
    let job = ctx.job;
    let seats: Vec<Value> = plan
        .seats
        .iter()
        .map(|seat| {
            let deck = ctx.decks[&seat.deck].clone();
            match &job.pilot(&seat.pilot).kind {
                Kind::House { level } => json!({"pilot": "house", "level": level, "deck": deck}),
                Kind::Program { .. } | Kind::Mcp(_) => json!({"pilot": "chair", "deck": deck}),
            }
        })
        .collect();
    let mut body = json!({"format": job.format, "tag": job.tag, "seats": seats});
    let map = body.as_object_mut().expect("an object");
    if let Some(first) = mirror_of {
        map.insert("mirror_of".into(), json!(first));
    } else if job.mirror && plan.table == 0 {
        // The first table says how many tables will be dealt from its seed.
        map.insert("mirrors".into(), json!(job.seats.len() - 1));
    }
    if let Some(n) = job.free_mulligans {
        map.insert("free_mulligans".into(), json!(n));
    }
    if let Some(n) = job.starting_life {
        map.insert("starting_life".into(), json!(n));
    }
    if let Some(n) = job.decision_timeout_secs {
        map.insert("decision_timeout_secs".into(), json!(n));
    }
    body
}

fn play_table(ctx: &Ctx<'_>, plan: TablePlan, mirror_of: Option<String>) -> Played {
    let mut game_id = None;
    let mut status = None;
    let mut early = Vec::new();
    let mut pilots = Pilots::default();
    let result = drive(
        ctx,
        &plan,
        mirror_of.as_deref(),
        &mut game_id,
        &mut status,
        &mut pilots,
        &mut early,
    );
    match &result {
        Ok(()) => pilots.finish(GRACE),
        Err(_) => pilots.kill_all(),
    }
    let fatal = result
        .as_ref()
        .err()
        .is_some_and(|e| e.downcast_ref::<Refused>().is_some());
    Played {
        plan,
        game_id,
        mirror_of,
        status,
        abort: result.err().map(|e| format!("{e:#}")),
        early,
        fatal,
    }
}

/// Open, seat, start and watch one table.
fn drive(
    ctx: &Ctx<'_>,
    plan: &TablePlan,
    mirror_of: Option<&str>,
    game_id: &mut Option<String>,
    status: &mut Option<Status>,
    pilots: &mut Pilots,
    early: &mut Vec<(usize, Option<i32>)>,
) -> Result<()> {
    let gw = ctx.gateway;
    let reply = gw.post_json("/lab/tables", &table_body(ctx, plan, mirror_of))?;
    if matches!(reply.status, 401 | 403) {
        return Err(anyhow::Error::new(Refused(reply.status))
            .context(format!("opening the table: {}", reply.describe())));
    }
    if !reply.ok() {
        bail!("opening the table: {}", reply.describe());
    }
    let opened: Opened = reply.json()?;
    if opened.game_id.is_empty()
        || opened.game_id.len() > 64
        || !opened
            .game_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        bail!("the gateway named a game id this tool will not use in a path");
    }
    let id = opened.game_id.clone();
    *game_id = Some(id.clone());
    for seat in &plan.seats {
        let pilot = ctx.job.pilot(&seat.pilot);
        if matches!(pilot.kind, Kind::House { .. }) {
            continue;
        }
        if !opened.chairs.contains(&seat.seat) {
            bail!("chair {} is not open for a seat bridge", seat.seat);
        }
        if let Kind::Mcp(mcp) = &pilot.kind {
            seat_mcp(ctx, &id, seat.seat, pilot, mcp, pilots)
                .with_context(|| format!("pilot `{}` in chair {}", seat.pilot, seat.seat))?;
            continue;
        }
        let Kind::Program { program, args, env } = &pilot.kind else {
            continue;
        };
        let reply = gw.post_empty(&format!("/lobby/games/{id}/chairs/{}/ticket", seat.seat))?;
        if !reply.ok() {
            bail!("ticket for chair {}: {}", seat.seat, reply.describe());
        }
        // Not `Reply::json`: its error would echo a body that holds a ticket.
        let ticket: Ticket = serde_json::from_str(&reply.body)
            .map_err(|_| anyhow!("chair {}: the answer was no ticket", seat.seat))?;
        pilots
            .spawn(
                program,
                args,
                env,
                &Vars {
                    game: &id,
                    seat: seat.seat,
                    gateway: gw.base(),
                },
                &ticket.ticket,
                &log_path(&ctx.out_dir, &id, seat.seat),
            )
            .with_context(|| format!("pilot `{}` in chair {}", seat.pilot, seat.seat))?;
    }
    start(gw, &id)?;
    *status = Some(watch(gw, &id, pilots, early)?);
    Ok(())
}

/// Seat a language model over MCP: reserve the chair, start its worker with
/// the bootstrap, start its controller with the invitation, say ready. The
/// seat token and the enrollment code travel on stdin and in the one ready
/// request, nowhere else.
fn seat_mcp(
    ctx: &Ctx<'_>,
    id: &str,
    seat: usize,
    pilot: &Pilot,
    mcp: &Mcp,
    pilots: &mut Pilots,
) -> Result<()> {
    #[derive(serde::Deserialize)]
    struct Grant {
        seat_token: String,
    }
    let gw = ctx.gateway;
    let reply = gw.post_empty(&format!("/lobby/games/{id}/chairs/{seat}/mcp"))?;
    if !reply.ok() {
        bail!("reserving the chair: {}", reply.describe());
    }
    // Not `Reply::json`: its error would echo a body that holds a token.
    let grant: Grant =
        serde_json::from_str(&reply.body).map_err(|_| anyhow!("the answer was no chair grant"))?;
    let (code, sha) = crate::mcp::enrollment()?;
    let bootstrap = crate::mcp::bootstrap(&crate::mcp::Inputs {
        gateway: gw.base(),
        game: id,
        seat,
        chair_token: &grant.seat_token,
        enrollment_sha256: &sha,
        expires_unix: crate::mcp::now_unix()? + crate::mcp::LIFETIME_SECS,
        forward_reports: mcp.forward_reports,
        tool: &mcp.tool,
        model: pilot.model.as_deref().unwrap_or_default(),
        effort: pilot.effort.as_deref().unwrap_or_default(),
    });
    let port = pilots
        .spawn_worker(
            &mcp.worker,
            &mcp.env,
            seat,
            &bootstrap.to_string(),
            &log_path(&ctx.out_dir, id, seat),
            WORKER_READY,
        )
        .context("the seat worker")?;
    pilots
        .spawn_line(
            &mcp.controller,
            &mcp.controller_args,
            &mcp.env,
            &Vars {
                game: id,
                seat,
                gateway: gw.base(),
            },
            crate::pilot::Input::Closed(&crate::mcp::invitation(port, &code)),
            &controller_log_path(&ctx.out_dir, id, seat),
        )
        .context("the controller")?;
    // The worker says the chair is ready once the controller enrolled
    // (`operator_ready`); `start` waits for it.
    Ok(())
}

/// Start the table once every chair is ready (`409 not everyone is ready`
/// until then; any other refusal ends the table).
fn start(gw: &Gateway, id: &str) -> Result<()> {
    let begun = Instant::now();
    loop {
        let reply = gw.post_empty(&format!("/lobby/games/{id}/start"))?;
        if reply.ok() {
            return Ok(());
        }
        if reply.status != 409 || !reply.body.contains("not everyone is ready") {
            bail!("starting the table: {}", reply.describe());
        }
        if begun.elapsed() >= START_FOR {
            bail!("chairs not ready after {} s", START_FOR.as_secs());
        }
        std::thread::sleep(START_EVERY);
    }
}

/// Look at the table until it is over or gone, and at its pilots' children
/// on every look. A child seen gone is counted only when the table was still
/// running at the next look of the gateway: a bridge that leaves after the
/// end is no early exit. The others are not killed; the table is played out.
fn watch(
    gw: &Gateway,
    id: &str,
    pilots: &mut Pilots,
    early: &mut Vec<(usize, Option<i32>)>,
) -> Result<Status> {
    let begun = Instant::now();
    let mut failures = 0;
    let mut looked_again = false;
    loop {
        let suspects = pilots.exited();
        match gw.get(&format!("/lab/tables/{id}")) {
            Ok(reply) if reply.status == 404 => bail!("the gateway forgot the table"),
            Ok(reply) => match reply.json::<Status>() {
                Ok(status) if status.state == "gone" && !looked_again => {
                    // The room may close an instant before the end is booked.
                    looked_again = true;
                    std::thread::sleep(POLL_EVERY);
                    continue;
                }
                Ok(status) if status.finished() => return Ok(status),
                Ok(_) => {
                    failures = 0;
                    for suspect in suspects {
                        if !early.iter().any(|(seat, _)| *seat == suspect.0) {
                            early.push(suspect);
                        }
                    }
                }
                Err(e) => {
                    failures += 1;
                    if failures >= POLL_FAILURES {
                        return Err(e.context("watching the table"));
                    }
                }
            },
            Err(e) => {
                failures += 1;
                if failures >= POLL_FAILURES {
                    return Err(e.context("watching the table"));
                }
            }
        }
        if begun.elapsed() >= PLAY_FOR {
            bail!("the table took longer than {} h", PLAY_FOR.as_secs() / 3600);
        }
        std::thread::sleep(POLL_EVERY);
    }
}

/// Why `table` is void: a pilot's child exited before the table ended. An
/// aborted table is not void, it is aborted.
fn void_text(table: &Played) -> Option<String> {
    if table.abort.is_some() {
        return None;
    }
    let (seat, code) = table.early.first()?;
    let pilot = table
        .plan
        .seats
        .iter()
        .find(|s| s.seat == *seat)
        .map_or("?", |s| s.pilot.as_str());
    let code = code.map_or_else(|| "signal".to_owned(), |c| c.to_string());
    Some(format!(
        "seat {seat} pilot `{pilot}` exited early (code {code})"
    ))
}

/// The manifest line of `table`, and its place in the results.
fn record(ctx: &Ctx<'_>, table: &Played) -> Result<()> {
    let job = ctx.job;
    let state = if table.abort.is_some() {
        "aborted"
    } else {
        table
            .status
            .as_ref()
            .map_or("aborted", |s| s.state.as_str())
    };
    let seats = table
        .plan
        .seats
        .iter()
        .map(|seat| {
            let pilot: &Pilot = job.pilot(&seat.pilot);
            SeatLine {
                seat: seat.seat,
                pilot: &seat.pilot,
                label: pilot.label.as_deref(),
                model: pilot.model.as_deref(),
                effort: pilot.effort.as_deref(),
                level: match &pilot.kind {
                    Kind::House { level } => Some(level),
                    _ => None,
                },
                tool: match &pilot.kind {
                    Kind::Mcp(mcp) => Some(&mcp.tool),
                    _ => None,
                },
                deck: &seat.deck,
                exited_early: table.early.iter().any(|(s, _)| *s == seat.seat),
            }
        })
        .collect();
    let status = table.status.as_ref();
    let void = void_text(table);
    let line = Line {
        job: &ctx.run_id,
        tag: &job.tag,
        deal: table.plan.deal,
        table: table.plan.table,
        game_id: table.game_id.as_deref(),
        mirror_of: table.mirror_of.as_deref(),
        format: &job.format,
        seed: status.and_then(|s| s.seed.as_deref()),
        seats,
        state,
        winners: status.and_then(|s| s.winners.as_deref()),
        turn: status.and_then(|s| s.turn),
        reason: status.and_then(|s| s.reason.as_deref()),
        abort: table.abort.as_deref(),
        void: void.as_deref(),
    };
    let mut text = serde_json::to_string(&line).context("writing a manifest line")?;
    text.push('\n');
    {
        let mut file = ctx
            .manifest
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        file.write_all(text.as_bytes())
            .and_then(|()| file.flush())
            .context("writing the manifest")?;
    }
    eprintln!(
        "deal {} table {} {} {state}{}",
        table.plan.deal,
        table.plan.table,
        table.game_id.as_deref().unwrap_or("-"),
        table
            .abort
            .as_deref()
            .map_or_else(String::new, |why| format!(": {why}")),
    );
    ctx.results
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(TableResult {
            deal: table.plan.deal,
            table: table.plan.table,
            pilots: table.plan.seats.iter().map(|s| s.pilot.clone()).collect(),
            state: state.to_owned(),
            winners: status.and_then(|s| s.winners.clone()).unwrap_or_default(),
            void: void.is_some(),
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;

    fn job() -> Job {
        Job::parse(
            r#"{"gateway":"http://127.0.0.1:1","tag":"t","format":"highlander","deals":1,
            "free_mulligans":2,"mirror":true,
            "seats":[{"pilot":"h","decks":["a"]},{"pilot":"p","decks":["b"]}],
            "pilots":{"h":{"house":"expert"},"p":{"program":"/bin/x"}}}"#,
            PathBuf::from("."),
        )
        .unwrap()
    }

    #[test]
    fn the_table_body_follows_the_gateway_s_shape() {
        let job = job();
        let gateway = Gateway::new(&job.gateway, Session::from_line("tok").unwrap());
        let decks: BTreeMap<String, Value> = [
            ("a".to_owned(), json!({"name": "A"})),
            ("b".to_owned(), json!({"name": "B"})),
        ]
        .into();
        let dir = tempfile::tempdir().unwrap();
        let ctx = Ctx {
            job: &job,
            gateway: &gateway,
            decks: &decks,
            out_dir: dir.path().to_path_buf(),
            run_id: "r".into(),
            manifest: Mutex::new(std::fs::File::create(dir.path().join("m")).unwrap()),
            results: Mutex::new(Vec::new()),
            next: AtomicU32::new(0),
            stop: AtomicBool::new(false),
        };
        let tables = schedule::deal(&job, 0);
        let body = table_body(&ctx, &tables[1], Some("first"));
        assert_eq!(body["format"], "highlander");
        assert_eq!(body["mirror_of"], "first");
        assert_eq!(body["free_mulligans"], 2);
        assert!(body.get("starting_life").is_none());
        // Table 1 swaps the pilots: the program sits in chair 0, the house in 1.
        assert_eq!(body["seats"][0]["pilot"], "chair");
        assert_eq!(body["seats"][0]["deck"]["name"], "A");
        assert_eq!(body["seats"][1]["pilot"], "house");
        assert_eq!(body["seats"][1]["level"], "expert");
        assert_eq!(body["seats"][1]["deck"]["name"], "B");
        assert!(
            table_body(&ctx, &tables[0], None)
                .get("mirror_of")
                .is_none()
        );
    }
}
