//! A `dev-control` build's way to show every state of the update card
//! without a release: `POST /shell {"update":{…}}` feeds the face the
//! [`Report`]s the updater's thread would send, and `receive` takes them by
//! the thread's own path, so what the harness photographs is what a player
//! sees (`docs/client/update.md` §"Updating").
//!
//! - `{"stage":"offered","version":"0.1.0-beta.9","size":150000000,"notes":"…"}`:
//!   release details & notes for the card's "What's new" and "Details" folds
//! - `{"stage":"found","version":"0.1.0-beta.9","size":150000000}`
//! - `{"stage":"downloading","received":45000000,"total":150000000,
//!   "rate":3200000,"left":33,"streams":4,"reused":0,"retries":0,"sparkline":true}`
//!   (all fields optional except `stage`)
//! - `{"stage":"retrying","attempt":2,"of":6,"wait_secs":2,"why":"HTTP 503"}`
//! - `{"stage":"paused","version":…,"received":45000000,"total":150000000}`
//! - `{"stage":"cancelled","version":…}`
//! - `{"stage":"verifying"}`, `{"stage":"unpacking"}`
//! - `{"stage":"staging-index","old":true}`: warn about an old staging index
//! - `{"stage":"staged","version":…}`: ready to install
//! - `{"stage":"failed","version":…,"reason":…}`: the download stopped
//! - `{"stage":"nospace","version":…,"need":420000000,"free":180000000}`
//! - `{"stage":"available","version":…,"why":"dev|off|unsigned|folder|cancelled|other"}`
//! - `{"stage":"updated","version":…}`, `{"stage":"moved"}`,
//!   `{"stage":"kept"}`: the cards the start shows, set directly
//! - `{"stage":"simulate","version":…,"size":150000000,"ms":8000}`: a whole
//!   download in real time on a line whose speed wanders, its readings from
//!   the updater's own [`Meter`] (with sparkline + a brief retry), then
//!   verifying, unpacking and ready.
//!
//! The release page it names is a loopback address, which the face opens
//! only as a stub's; nothing here asks the network.

use crate::update::{Shown, UpdateNotice, UpdatePlace};
use baylee_update::check::{Interrupt, Manual, Outcome};
use baylee_update::progress::{Meter, Retry, Stage, Transfer};
use baylee_update::release::{Details, archive_name};
use baylee_update::service::Report;
use bevy::prelude::*;
use serde_json::Value;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The release page a fed report names.
const PAGE: &str = "http://127.0.0.1/";

/// The version a fed report names when the harness gives none.
const VERSION: &str = "0.1.0-beta.9";

/// A download's size when the harness gives none: about a release's.
const SIZE: u64 = 150_000_000;

/// Sample release notes for preview states.
const SAMPLE_NOTES: &str = "\
## What's new
- Resumable, parallel updates with live speed graph and pause/resume controls
- Streaming SHA-256 + Ed25519 signature verification before unpacking
- Disk-space pre-flight checks and copyable error details";

type Feed = (Mutex<Sender<Report>>, Mutex<Receiver<Report>>);

fn feed_channel() -> &'static Feed {
    static FEED: OnceLock<Feed> = OnceLock::new();
    FEED.get_or_init(|| {
        let (sender, receiver) = mpsc::channel();
        (Mutex::new(sender), Mutex::new(receiver))
    })
}

fn send(report: Report) {
    if let Ok(sender) = feed_channel().0.lock() {
        let _ = sender.send(report);
    }
}

/// What the harness fed since the last frame.
pub(super) fn fed() -> Vec<Report> {
    feed_channel()
        .1
        .lock()
        .map_or_default(|receiver| receiver.try_iter().collect())
}

fn sample_details(version: &str, size: u64, notes: Option<&str>) -> Details {
    let target = baylee_build::TARGET.to_owned();
    Details {
        version: version.to_owned(),
        tag: format!("v{version}"),
        page: PAGE.to_owned(),
        notes: Some(notes.unwrap_or(SAMPLE_NOTES).to_owned()),
        published: Some("2026-11-29T18:00:00Z".to_owned()),
        size: Some(size),
        asset: Some(archive_name(version, &target)),
        target,
    }
}

/// `/shell`'s `"update"` knob: feeds the report it describes and answers a
/// JSON member for the reply; `None` when the body has no such knob.
#[allow(clippy::too_many_lines)] // one arm per preview stage
pub(crate) fn feed(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    let knob = value.get("update")?;
    let text = |key: &str| knob.get(key).and_then(Value::as_str);
    let number = |key: &str| knob.get(key).and_then(Value::as_u64);
    let flag = |key: &str| knob.get(key).and_then(Value::as_bool).unwrap_or(false);
    let version = text("version").unwrap_or(VERSION).to_owned();
    let page = PAGE.to_owned();
    let stage = text("stage").unwrap_or_default();
    let report = match stage {
        "staging-index" => Report::Stage(Stage::OldStagingIndex(flag("old"))),
        "offered" => Report::Stage(Stage::Offered(sample_details(
            &version,
            number("size").unwrap_or(SIZE),
            text("notes"),
        ))),
        "found" => {
            let size = number("size").unwrap_or(SIZE);
            if text("notes").is_some() {
                send(Report::Stage(Stage::Offered(sample_details(
                    &version,
                    size,
                    text("notes"),
                ))));
            }
            Report::Stage(Stage::Found {
                version,
                page,
                size,
            })
        }
        "downloading" => {
            let total = number("total").unwrap_or(SIZE);
            let received = number("received").unwrap_or(total / 3).min(total);
            let rate = number("rate");
            let streams = u8::try_from(number("streams").unwrap_or(4)).unwrap_or(4);
            let reused = number("reused").unwrap_or(0);
            let retries = u32::try_from(number("retries").unwrap_or(0)).unwrap_or(0);
            if flag("sparkline") {
                let base = rate.unwrap_or(3_200_000);
                for step in 0..16u64 {
                    let wave = 70 + ((step * 17) % 45);
                    let sample = base.saturating_mul(wave) / 100;
                    send(Report::Stage(Stage::Downloading(Transfer {
                        received: received.saturating_mul(step + 1) / 16,
                        total,
                        rate: Some(sample),
                        left: number("left"),
                        average: Some(base),
                        peak: Some(base.saturating_mul(115) / 100),
                        elapsed_ms: (step + 1) * 500,
                        streams,
                        reused_bytes: reused,
                        retries,
                    })));
                }
            }
            Report::Stage(Stage::Downloading(Transfer {
                received,
                total,
                rate,
                left: number("left"),
                average: number("average").or(rate),
                peak: number("peak").or_else(|| rate.map(|r| r.saturating_mul(115) / 100)),
                elapsed_ms: number("elapsed_ms").unwrap_or(14_000),
                streams,
                reused_bytes: reused,
                retries,
            }))
        }
        "retrying" => Report::Stage(Stage::Retrying(Retry {
            attempt: u32::try_from(number("attempt").unwrap_or(2)).unwrap_or(2),
            of: u32::try_from(number("of").unwrap_or(6)).unwrap_or(6),
            wait_secs: number("wait_secs").unwrap_or(2),
            why: text("why").unwrap_or("HTTP 503").to_owned(),
        })),
        "paused" => {
            let total = number("total").unwrap_or(SIZE);
            let received = number("received").unwrap_or(total / 3).min(total);
            Report::Done(Outcome::Paused {
                version,
                page,
                received,
                total,
            })
        }
        "cancelled" => Report::Done(Outcome::Cancelled { version, page }),
        "verifying" => Report::Stage(Stage::Verifying),
        "unpacking" => Report::Stage(Stage::Unpacking),
        "staged" => Report::Done(Outcome::Staged { version, page }),
        "failed" => Report::Done(Outcome::Available {
            version,
            page,
            why: Manual::Download(
                text("reason")
                    .unwrap_or("connection reset by peer")
                    .to_owned(),
            ),
        }),
        "nospace" => Report::Done(Outcome::Available {
            version,
            page,
            why: Manual::NoSpace {
                need: number("need").unwrap_or(420_000_000),
                free: number("free").unwrap_or(180_000_000),
            },
        }),
        "available" => Report::Done(Outcome::Available {
            version,
            page,
            why: match text("why") {
                Some("off") => Manual::Off,
                Some("unsigned") => Manual::Unsigned,
                Some("folder") => Manual::NotWritable("permission denied".into()),
                Some("cancelled") => Manual::Interrupted(Interrupt::Cancelled),
                Some("other") => Manual::NoArchive,
                _ => Manual::DevBuild,
            },
        }),
        // The two cards no report leads to: the first start after an
        // update, and after a move (and its answer, which puts it away).
        "updated" => return Some(direct(Direct::Updated(version), stage)),
        "moved" => {
            return Some(direct(
                Direct::Moved(
                    "/Users/you/Applications/Baylee.app".into(),
                    "/Users/you/Downloads/Baylee.app".into(),
                ),
                stage,
            ));
        }
        "kept" => return Some(direct(Direct::Kept, stage)),
        "simulate" => {
            let length = Duration::from_millis(number("ms").unwrap_or(8_000).clamp(500, 120_000));
            return Some(
                match simulate(version, number("size").unwrap_or(SIZE), length) {
                    Ok(()) => "\"update\":\"simulate\"".to_owned(),
                    Err(err) => format!("\"update\":\"no thread: {err}\""),
                },
            );
        }
        _ => {
            return Some(
                "\"update\":\"unknown stage: offered found downloading retrying paused cancelled \
                 verifying unpacking staged failed nospace available updated moved kept simulate staging-index\""
                    .to_owned(),
            );
        }
    };
    send(report);
    Some(format!("\"update\":\"{stage}\""))
}

/// What the harness sets on the face directly: the states the updater's
/// thread never reports, because they come from the start.
pub(super) enum Direct {
    /// "Updated to X", as the first start after an update says it.
    Updated(String),
    /// The first start after a move: where it runs now, the old copy.
    Moved(String, String),
    /// The old copy kept: the move's question answered.
    Kept,
}

static DIRECT: Mutex<Vec<Direct>> = Mutex::new(Vec::new());

fn direct(change: Direct, stage: &str) -> String {
    if let Ok(mut queue) = DIRECT.lock() {
        queue.push(change);
    }
    format!("\"update\":\"{stage}\"")
}

/// Applies what [`direct`] queued, on the app's thread.
pub(super) fn apply_direct(mut notice: ResMut<UpdateNotice>, mut place: ResMut<UpdatePlace>) {
    let changes: Vec<Direct> = match DIRECT.lock() {
        Ok(mut queue) if !queue.is_empty() => queue.drain(..).collect(),
        _ => return,
    };
    for change in changes {
        match change {
            Direct::Updated(version) => notice.show(Shown::Updated {
                version,
                page: Some(PAGE.to_owned()),
            }),
            Direct::Moved(now, old) => place.moved = Some((now, old)),
            Direct::Kept => place.moved = None,
        }
    }
}

/// A whole download of `size` bytes over about `length`, on a thread of its
/// own as the updater's is: begun, offered, found, the readings of the
/// updater's [`Meter`] on a line whose speed wanders (filling the sparkline,
/// with one simulated retry around 40%), then verifying, unpacking and ready.
fn simulate(version: String, size: u64, length: Duration) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("update-simulation".into())
        .spawn(move || {
            send(Report::Checking { at: Instant::now() });
            send(Report::Stage(Stage::Offered(sample_details(
                &version, size, None,
            ))));
            send(Report::Stage(Stage::Found {
                version: version.clone(),
                page: PAGE.to_owned(),
                size,
            }));
            let began = Instant::now();
            let mut meter = Meter::new(size);
            meter.set_streams(4);
            if let Some(reading) = meter.feed(Duration::ZERO, 0) {
                send(Report::Stage(Stage::Downloading(reading)));
            }
            #[allow(clippy::cast_precision_loss)] // a simulated line's speed
            let mean = size as f64 / length.as_secs_f64();
            let (mut received, mut last) = (0_u64, Duration::ZERO);
            let mut retried = false;
            while received < size {
                std::thread::sleep(Duration::from_millis(16));
                let at = began.elapsed();
                if !retried && received >= size * 2 / 5 {
                    retried = true;
                    meter.set_retries(1);
                    send(Report::Stage(Stage::Retrying(Retry {
                        attempt: 2,
                        of: 6,
                        wait_secs: 1,
                        why: "HTTP 503".into(),
                    })));
                    std::thread::sleep(Duration::from_millis(600));
                    last = began.elapsed();
                    continue;
                }
                let wander = 1.0 + 0.25 * (at.as_secs_f64() * 1.3).sin();
                let step = mean * wander * at.saturating_sub(last).as_secs_f64();
                last = at;
                // A positive step far below `u64::MAX`.
                received = (received + step as u64).min(size);
                if let Some(reading) = meter.feed(at, received) {
                    send(Report::Stage(Stage::Downloading(reading)));
                }
            }
            send(Report::Stage(Stage::Verifying));
            std::thread::sleep(Duration::from_millis(1_400));
            send(Report::Stage(Stage::Unpacking));
            std::thread::sleep(Duration::from_millis(1_000));
            send(Report::Done(Outcome::Staged {
                version,
                page: PAGE.to_owned(),
            }));
        })
        .map(|_| ())
}
