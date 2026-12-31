//! The download engine against an origin that behaves as real ones do,
//! and as they fail: ranges honoured or not, connections shared, a drop in
//! the middle, `503`s, a stall, a file that changed, bytes that are not the
//! signed ones, and a player who pauses, resumes and cancels.

mod support;

use baylee_update::apply::{self, Install};
use baylee_update::check::{Checker, Context, Manual, Outcome};
use baylee_update::download::Manners;
use baylee_update::download::Tuning;
use baylee_update::pace::Pace;
use baylee_update::plan::Os;
use baylee_update::progress::{Stage, Transfer};
use baylee_update::service::{Command, Report, Service, Settings};
use baylee_update::sign::{self, SigningKey};
use sha2::{Digest as _, Sha256};
use std::time::{Duration, Instant};
use support::{Fault, Origin, installed};

const OLD: &str = "0.1.0-beta.2";
const NEWER: &str = "0.1.0-beta.3";
const OS: Os = Os::Linux;

fn key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

/// Quick pauses and a short stall, small segments so a test archive of a
/// few hundred KiB is shared between connections.
fn quick(streams: usize) -> Tuning {
    Tuning {
        streams,
        parallel_min: 64 * 1024,
        segment: 64 * 1024,
        attempts: 4,
        backoff: Duration::from_millis(10),
        stall: Duration::from_millis(400),
        ..Tuning::default()
    }
}

/// A release on `origin`: an archive for `OS` with a large, incompressible
/// file in it, its signature and checksum, and the releases list.
fn publish(origin: &Origin) -> (String, Vec<u8>) {
    publish_padded(origin, 600 * 1024)
}

/// [`publish`], the large file `pad` bytes long.
fn publish_padded(origin: &Origin, pad: usize) -> (String, Vec<u8>) {
    let (name, bytes) = support::padded_archive(OS, NEWER, pad);
    let signature = sign::sign(&key(), &bytes);
    let digest = sign::hex_of(&Sha256::digest(&bytes));
    let assets = serde_json::json!([
        {"name": name, "size": bytes.len(),
         "browser_download_url": format!("{}/dl/{name}", origin.base)},
        {"name": format!("{name}.sig"), "size": 89,
         "browser_download_url": format!("{}/dl/{name}.sig", origin.base)},
        {"name": format!("{name}.sha256"), "size": 100,
         "browser_download_url": format!("{}/dl/{name}.sha256", origin.base)},
    ]);
    let releases = serde_json::json!([
        {"tag_name": format!("v{NEWER}"), "draft": false, "prerelease": true,
         "html_url": format!("{}/page/v{NEWER}", origin.base),
         "body": "## Fixed\n- downloads resume", "assets": assets},
    ]);
    origin.file("/releases", releases.to_string().into_bytes());
    origin.file(&format!("/dl/{name}.sig"), signature.into_bytes());
    origin.file(
        &format!("/dl/{name}.sha256"),
        format!("{digest}  {name}\n").into_bytes(),
    );
    origin.file(&format!("/dl/{name}"), bytes.clone());
    (format!("/dl/{name}"), bytes)
}

fn context(install: &Install) -> Context {
    Context {
        current: semver::Version::parse(OLD).unwrap(),
        target: support::target(OS).into(),
        install: Ok(install.clone()),
        keys: vec![key().verifying_key()],
        installs: Ok(()),
    }
}

fn checker(origin: &Origin, tuning: Tuning) -> Checker {
    let mut checker = Checker::new(format!("{}/releases", origin.base), OLD);
    checker.tune(tuning);
    checker
}

/// One check, every stage it said.
fn run(checker: &mut Checker, install: &Install) -> (Outcome, Vec<Stage>) {
    let mut said = Vec::new();
    let outcome = checker.run_reporting(&context(install), &mut |stage| {
        said.push(stage);
        true
    });
    (outcome, said)
}

fn readings(said: &[Stage]) -> Vec<Transfer> {
    said.iter()
        .filter_map(|stage| match stage {
            Stage::Downloading(reading) => Some(*reading),
            _ => None,
        })
        .collect()
}

/// Whether a file name is a download's part.
fn is_part(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("part"))
}

fn names_in(install: &Install) -> Vec<String> {
    std::fs::read_dir(install.stage()).map_or_default(|dir| {
        dir.flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    })
}

fn staged_newer(outcome: &Outcome, install: &Install) {
    assert!(matches!(outcome, Outcome::Staged { .. }), "{outcome:?}");
    assert_eq!(apply::staged(install).unwrap().version, NEWER);
    let left = names_in(install);
    assert!(
        left.iter()
            .all(|n| !n.contains(".part") && !n.ends_with(".tar.gz")),
        "nothing of the download is left: {left:?}"
    );
}

/// A server that honours ranges gets the archive in segments over several
/// connections at once; the readings add up, say how many connections, and
/// the archive is verified and staged.
#[test]
fn a_large_archive_is_shared_between_connections() {
    let origin = Origin::start();
    let (path, bytes) = publish(&origin);
    // Slow enough that the connections are open at the same time.
    origin.set_pace(Duration::from_millis(5));
    let (_, install, _) = installed(OS, OLD, "dl-parallel");
    let mut checker = checker(&origin, quick(4));
    let (outcome, said) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    let asked = origin.requests_for(&path);
    let segments = bytes.len().div_ceil(64 * 1024);
    assert_eq!(asked.len(), segments, "one request a segment: {asked:?}");
    assert!(
        asked.iter().all(|r| r.range.is_some()),
        "every one a range: {asked:?}"
    );
    assert!(
        origin.most_at_once() > 1,
        "connections overlapped: {}",
        origin.most_at_once()
    );
    let readings = readings(&said);
    assert_eq!(readings.last().unwrap().received, bytes.len() as u64);
    // The offer said what the release is about before anything was fetched.
    let Some(Stage::Offered(details)) = said.first() else {
        panic!("{said:?}");
    };
    assert_eq!(
        details.notes.as_deref(),
        Some("## Fixed\n- downloads resume")
    );
    assert_eq!(details.size, Some(bytes.len() as u64));
}

/// A server that ignores `Range` answers the first request with the whole
/// archive: it is read as one stream, with no second request.
#[test]
fn without_ranges_it_falls_back_to_one_stream() {
    let origin = Origin::start();
    origin.set_ranges(false);
    let (path, _) = publish(&origin);
    let (_, install, _) = installed(OS, OLD, "dl-noranges");
    let mut checker = checker(&origin, quick(4));
    let (outcome, _) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    assert_eq!(origin.requests_for(&path).len(), 1);
}

/// The player's switch: one connection, one plain request.
#[test]
fn parallel_downloads_off_is_one_plain_request() {
    let origin = Origin::start();
    let (path, _) = publish(&origin);
    let (_, install, _) = installed(OS, OLD, "dl-serial");
    let mut checker = checker(&origin, quick(4));
    checker.set_parallel(false);
    let (outcome, _) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    let asked = origin.requests_for(&path);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].range, None);
}

/// A connection that drops half way is asked again for the rest only,
/// with `If-Range` naming the file it was reading.
#[test]
fn a_dropped_connection_resumes_with_a_range() {
    let origin = Origin::start();
    let (path, bytes) = publish(&origin);
    origin.fault(&path, Fault::DropAfter(200_000));
    let (_, install, _) = installed(OS, OLD, "dl-drop");
    let mut checker = checker(&origin, quick(1));
    let (outcome, said) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    let asked = origin.requests_for(&path);
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[0].range, None);
    assert_eq!(
        asked[1].range.as_deref(),
        Some(format!("bytes=200000-{}", bytes.len() - 1).as_str())
    );
    assert_eq!(asked[1].if_range.as_deref(), Some(origin.etag().as_str()));
    assert!(
        said.iter()
            .any(|s| matches!(s, Stage::Retrying(r) if r.attempt == 2)),
        "the retry was said: {said:?}"
    );
}

/// `503`s are waited out, `Retry-After` obeyed, each retry said.
#[test]
fn transient_errors_are_retried_with_backoff() {
    let origin = Origin::start();
    let (path, _) = publish(&origin);
    origin.fault(&path, Fault::Status(503, None));
    origin.fault(&path, Fault::Status(429, Some(0)));
    origin.fault(&path, Fault::Status(502, None));
    let (_, install, _) = installed(OS, OLD, "dl-503");
    let mut checker = checker(&origin, quick(1));
    let (outcome, said) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    let retries: Vec<_> = said
        .iter()
        .filter_map(|s| match s {
            Stage::Retrying(r) => Some((r.attempt, r.why.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        retries,
        [
            (2, "HTTP 503".to_owned()),
            (3, "HTTP 429".to_owned()),
            (4, "HTTP 502".to_owned())
        ]
    );
    assert_eq!(readings(&said).last().unwrap().retries, 3);
}

/// A connection that goes silent fails after the stall time, not never,
/// and the rest arrives over a new one.
#[test]
fn a_stalled_connection_is_given_up_and_resumed() {
    let origin = Origin::start();
    let (path, _) = publish(&origin);
    origin.fault(&path, Fault::StallAfter(100_000, Duration::from_secs(5)));
    let (_, install, _) = installed(OS, OLD, "dl-stall");
    let mut checker = checker(&origin, quick(1));
    let began = Instant::now();
    let (outcome, said) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    assert!(
        began.elapsed() < Duration::from_secs(4),
        "{:?}",
        began.elapsed()
    );
    assert!(
        said.iter()
            .any(|s| matches!(s, Stage::Retrying(r) if r.why.contains("stalled"))),
        "{said:?}"
    );
    let asked = origin.requests_for(&path);
    assert_eq!(
        asked[1]
            .range
            .as_deref()
            .map(|r| r.starts_with("bytes=100000-")),
        Some(true)
    );
}

/// A server that keeps failing is given up on after the attempts, with a
/// reason that names neither address nor header; what arrived is kept, and
/// the next check continues from it.
#[test]
fn a_failing_server_is_given_up_and_the_next_check_resumes() {
    let origin = Origin::start();
    let (path, bytes) = publish(&origin);
    origin.fault(&path, Fault::DropAfter(150_000));
    for _ in 0..4 {
        origin.fault(&path, Fault::Status(503, None));
    }
    let (_, install, _) = installed(OS, OLD, "dl-giveup");
    let mut checker = checker(&origin, quick(1));
    let (outcome, _) = run(&mut checker, &install);
    let Outcome::Available {
        why: Manual::Download(why),
        ..
    } = &outcome
    else {
        panic!("{outcome:?}");
    };
    assert!(
        why.contains("HTTP 503") && why.contains("tried 4 times"),
        "{why}"
    );
    assert!(!why.contains("127.0.0.1") && !why.contains("http"), "{why}");
    let left = names_in(&install);
    assert!(left.iter().any(|n| is_part(n)), "{left:?}");
    assert!(left.iter().any(|n| n.ends_with(".part.json")), "{left:?}");
    // The server is well again: the rest, and only the rest.
    let (outcome, said) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    let last = origin.requests_for(&path).pop().unwrap();
    assert_eq!(
        last.range.as_deref(),
        Some(format!("bytes=150000-{}", bytes.len() - 1).as_str())
    );
    assert_eq!(readings(&said)[0].reused_bytes, 150_000);
}

/// The file changed on the server between two attempts: `If-Range` no
/// longer matches, the server sends it whole, and it is read whole.
#[test]
fn a_file_that_changed_is_fetched_again_from_its_start() {
    let origin = Origin::start();
    let (path, _) = publish(&origin);
    origin.fault(&path, Fault::DropAfter(150_000));
    let (_, install, _) = installed(OS, OLD, "dl-changed");
    let mut tuning = quick(1);
    tuning.attempts = 1;
    let mut checker = checker(&origin, tuning);
    let (outcome, _) = run(&mut checker, &install);
    assert!(matches!(outcome, Outcome::Available { .. }), "{outcome:?}");
    origin.set_etag("\"other\"");
    let (outcome, _) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
    let last = origin.requests_for(&path).pop().unwrap();
    assert_eq!(last.if_range.as_deref(), Some("\"stub-1\""));
    assert_eq!(last.status, 200, "sent whole");
}

/// The same for a download shared between connections: a segment answered
/// with the whole file means the file is not the one being resumed, and the
/// download begins again as one stream.
#[test]
fn a_shared_download_of_a_changed_file_begins_again() {
    let origin = Origin::start();
    let (path, _) = publish(&origin);
    origin.fault(&path, Fault::DropAfter(10_000));
    let (_, install, _) = installed(OS, OLD, "dl-changed-par");
    let mut tuning = quick(4);
    tuning.attempts = 1;
    let mut checker = checker(&origin, tuning);
    let (outcome, _) = run(&mut checker, &install);
    assert!(matches!(outcome, Outcome::Available { .. }), "{outcome:?}");
    origin.set_etag("\"other\"");
    let (outcome, _) = run(&mut checker, &install);
    staged_newer(&outcome, &install);
}

/// Bytes that are not the signed ones (a proxy, a broken disk) are refused
/// before anything is unpacked, and nothing of them is kept: neither the
/// archive nor a part to resume from.
#[test]
fn corrupted_bytes_are_refused_and_nothing_is_kept() {
    for streams in [1, 4] {
        let origin = Origin::start();
        let (path, _) = publish(&origin);
        origin.fault(&path, Fault::Corrupt(1_000));
        let (_, install, _) = installed(OS, OLD, "dl-corrupt");
        let mut checker = checker(&origin, quick(streams));
        let (outcome, said) = run(&mut checker, &install);
        assert!(
            matches!(
                &outcome,
                Outcome::Available {
                    why: Manual::NotOurs(_),
                    ..
                }
            ),
            "{streams}: {outcome:?}"
        );
        assert!(
            !said.iter().any(|s| matches!(s, Stage::Unpacking)),
            "{said:?}"
        );
        assert_eq!(apply::staged(&install), None);
        let left = names_in(&install);
        assert!(
            left.iter()
                .all(|n| !n.contains(".part") && !n.ends_with(".tar.gz")),
            "{streams}: {left:?}"
        );
    }
}

fn until_done(service: &Service) -> Vec<Report> {
    let mut reports = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(report) = service.reports.recv_timeout(Duration::from_millis(200)) {
            let done = matches!(report, Report::Done(_));
            reports.push(report);
            if done {
                return reports;
            }
        }
    }
    panic!("no end: {reports:?}");
}

/// Waits until a reading has more than `bytes`.
fn until_received(service: &Service, bytes: u64, seen: &mut Vec<Report>) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(report) = service.reports.recv_timeout(Duration::from_millis(200)) {
            let enough =
                matches!(&report, Report::Stage(Stage::Downloading(r)) if r.received > bytes);
            seen.push(report);
            if enough {
                return;
            }
        }
    }
    panic!("never more than {bytes}: {seen:?}");
}

fn service(origin: &Origin, install: &Install, tuning: Tuning) -> Service {
    let api = format!("{}/releases", origin.base);
    Service::start_with(
        move |control| {
            let mut checker = Checker::with_control(api, OLD, control);
            checker.tune(tuning);
            checker
        },
        context(install),
        Settings::default(),
        false,
        Pace::every(Duration::from_hours(1)),
    )
    .unwrap()
}

/// Pause stops the download at once and keeps what arrived; no check of
/// its own starts while it is paused; resume continues from there and
/// stages it.
#[test]
fn pause_keeps_what_arrived_and_resume_continues() {
    for streams in [1, 3] {
        let origin = Origin::start();
        let (path, bytes) = publish(&origin);
        origin.set_pace(Duration::from_millis(60));
        let (_, install, _) = installed(OS, OLD, "dl-pause");
        let service = service(&origin, &install, quick(streams));
        let mut seen = Vec::new();
        until_received(&service, 64 * 1024, &mut seen);
        service.send(Command::Pause);
        let reports = until_done(&service);
        let Some(Report::Done(Outcome::Paused {
            received, total, ..
        })) = reports.last()
        else {
            panic!("{streams}: {reports:?}");
        };
        assert!(*received > 0 && *received < *total, "{received} of {total}");
        assert_eq!(*total, bytes.len() as u64);
        let left = names_in(&install);
        assert!(left.iter().any(|n| is_part(n)), "{left:?}");
        let asked = origin.requests_for(&path).len();
        // Paused: nothing more is asked.
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(origin.requests_for(&path).len(), asked);
        origin.set_pace(Duration::ZERO);
        service.send(Command::Resume);
        let reports = until_done(&service);
        assert!(
            matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
            "{streams}: {reports:?}"
        );
        let first = reports
            .iter()
            .find_map(|r| match r {
                Report::Stage(Stage::Downloading(reading)) => Some(*reading),
                _ => None,
            })
            .unwrap();
        assert!(first.reused_bytes > 0, "{first:?}");
        staged_newer(
            &Outcome::Staged {
                version: NEWER.into(),
                page: String::new(),
            },
            &install,
        );
    }
}

/// Cancel stops the download and throws away what arrived; the next check
/// waits for the player.
#[test]
fn cancel_throws_away_what_arrived() {
    let origin = Origin::start();
    let (path, _) = publish(&origin);
    origin.set_pace(Duration::from_millis(60));
    let (_, install, _) = installed(OS, OLD, "dl-cancel");
    let service = service(&origin, &install, quick(2));
    let mut seen = Vec::new();
    until_received(&service, 32 * 1024, &mut seen);
    service.send(Command::Cancel);
    let reports = until_done(&service);
    assert!(
        matches!(
            reports.last(),
            Some(Report::Done(Outcome::Cancelled { .. }))
        ),
        "{reports:?}"
    );
    let left = names_in(&install);
    assert!(left.iter().all(|n| !n.contains(".part")), "{left:?}");
    let asked = origin.requests_for(&path).len();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(origin.requests_for(&path).len(), asked);
    assert_eq!(apply::staged(&install), None);
}

/// [`service`], with a game on from its first moment and a short pace.
fn beside_a_game(origin: &Origin, install: &Install, streams: usize) -> Service {
    let api = format!("{}/releases", origin.base);
    Service::start_with(
        move |control| {
            control.behave(Manners::Quiet);
            let mut checker = Checker::with_control(api, OLD, control);
            checker.tune(quick(streams));
            checker
        },
        context(install),
        Settings::default(),
        false,
        Pace {
            first: [Duration::from_millis(50); 3],
            ..Pace::default()
        },
    )
    .unwrap()
}

/// While a game is on, a download keeps to one connection and a gentle rate,
/// and still ends with the update staged.
#[test]
fn beside_a_game_a_download_is_one_gentle_stream() {
    let origin = Origin::start();
    let (path, bytes) = publish(&origin);
    let (_, install, _) = installed(OS, OLD, "dl-quiet");
    let begun = Instant::now();
    let service = beside_a_game(&origin, &install, 3);
    let reports = until_done(&service);
    assert!(
        matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
        "{reports:?}"
    );
    let least = Duration::from_micros(bytes.len() as u64 * 8 / 10);
    assert!(begun.elapsed() >= least, "faster than the gentle rate");
    assert_eq!(origin.most_at_once(), 1);
    assert!(!origin.requests_for(&path).is_empty());
}

/// A download reads nothing while the game's own connection suffers, and is
/// neither paused nor failed by it. The game over, it ends at full speed.
///
/// What is on the line is what counts, and not what is read of it: the
/// connection is closed, and the next one goes on where it stopped. A server
/// that gives no ranges keeps its one connection.
#[test]
fn a_download_yields_to_the_games_connection_and_carries_on_after_it() {
    for ranges in [true, false] {
        yields(ranges);
    }
}

fn yields(ranges: bool) {
    let origin = Origin::start();
    let (path, bytes) = publish(&origin);
    origin.set_ranges(ranges);
    origin.set_pace(Duration::from_millis(100));
    let (_, install, _) = installed(OS, OLD, "dl-yield");
    // One stream: a short range would have been sent before it is looked at.
    let service = beside_a_game(&origin, &install, 1);
    let mut seen = Vec::new();
    until_received(&service, 32 * 1024, &mut seen);
    service.behave(Manners::Yield);
    std::thread::sleep(Duration::from_millis(600));
    let received = |reports: &mut dyn Iterator<Item = Report>| {
        reports
            .filter_map(|r| match r {
                Report::Stage(Stage::Downloading(r)) => Some(r.received),
                Report::Done(outcome) => panic!("ended: {outcome:?}"),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    received(&mut service.reports.try_iter());
    std::thread::sleep(Duration::from_millis(700));
    let mut held = received(&mut service.reports.try_iter());
    held.dedup();
    assert!(held.len() <= 1, "bytes arrived meanwhile: {held:?}");
    assert!(held.iter().all(|received| *received < bytes.len() as u64));
    assert_eq!(origin.open(), usize::from(!ranges), "ranges: {ranges}");
    let before = origin.requests_for(&path).len();
    origin.set_pace(Duration::ZERO);
    service.behave(Manners::Free);
    let reports = until_done(&service);
    assert!(
        matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
        "{reports:?}"
    );
    let after = &origin.requests_for(&path)[before..];
    assert_eq!(after.is_empty(), !ranges, "{after:?}");
    assert!(
        after
            .iter()
            .all(|asked| asked.status == 206 && asked.range.as_deref() != Some("bytes=0-")),
        "{after:?}"
    );
}

/// The switches are read while a download runs: installing or checking switched
/// off stops it with what has arrived, switched on again it goes on from there,
/// and one connection instead of several is enough from then on.
#[test]
fn a_switch_set_during_a_download_is_heard_at_once() {
    let on = Settings::default();
    for off in [
        Settings {
            install: false,
            ..on
        },
        Settings { check: false, ..on },
    ] {
        let origin = Origin::start();
        let (path, bytes) = publish(&origin);
        origin.set_pace(Duration::from_millis(60));
        let (_, install, _) = installed(OS, OLD, "dl-switch");
        let service = service(&origin, &install, quick(2));
        until_received(&service, 32 * 1024, &mut Vec::new());
        service.send(Command::Settings(off));
        let reports = until_done(&service);
        assert!(
            matches!(
                reports.last(),
                Some(Report::Done(Outcome::Available {
                    why: Manual::Off,
                    ..
                }))
            ),
            "{reports:?}"
        );
        let left = names_in(&install);
        assert!(left.iter().any(|n| is_part(n)), "{left:?}");
        let asked = origin.requests_for(&path).len();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(origin.requests_for(&path).len(), asked, "{off:?}");

        origin.set_pace(Duration::ZERO);
        service.send(Command::Settings(on));
        service.send(Command::CheckNow);
        let reports = until_done(&service);
        let resumed = reports.iter().any(|r| {
            matches!(r, Report::Stage(Stage::Downloading(r))
                if r.reused_bytes > 0 && r.reused_bytes < bytes.len() as u64)
        });
        assert!(resumed, "{reports:?}");
        assert!(apply::staged(&install).is_some());
    }
}

/// A client that quits in the middle: the folder is free a moment later, and
/// what arrived is there for the next start.
#[test]
fn a_client_that_quits_leaves_the_folder_at_once() {
    let origin = Origin::start();
    publish(&origin);
    origin.set_pace(Duration::from_millis(60));
    let (_, install, _) = installed(OS, OLD, "dl-quit");
    let service = service(&origin, &install, quick(2));
    until_received(&service, 32 * 1024, &mut Vec::new());
    let lock = std::fs::File::open(install.stage().join("mutation.lock")).unwrap();
    assert!(lock.try_lock().is_err(), "the download has it");
    service.quit();
    let begun = Instant::now();
    while lock.try_lock().is_err() {
        assert!(begun.elapsed() < Duration::from_secs(1));
        std::thread::sleep(Duration::from_millis(10));
    }
    let left = names_in(&install);
    assert!(left.iter().any(|n| is_part(n)), "{left:?}");
}

/// "Parallel downloads" switched off in the middle.
#[test]
fn a_download_shared_by_several_connections_ends_on_one() {
    let origin = Origin::start();
    publish(&origin);
    origin.set_pace(Duration::from_millis(60));
    let (_, install, _) = installed(OS, OLD, "dl-single");
    let service = service(&origin, &install, quick(3));
    until_received(&service, 32 * 1024, &mut Vec::new());
    service.send(Command::Settings(Settings {
        parallel: false,
        ..Settings::default()
    }));
    let reports = until_done(&service);
    assert!(
        matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
        "{reports:?}"
    );
    let streams: Vec<_> = reports
        .iter()
        .filter_map(|r| match r {
            Report::Stage(Stage::Downloading(r)) => Some(r.streams),
            _ => None,
        })
        .collect();
    let end = &streams[streams.len() * 2 / 3..streams.len() - 1];
    assert!(end.iter().all(|n| *n <= 1), "{streams:?}");
}

/// Not a check: serves a release of a real one's size for ten minutes, for a
/// client whose frames are measured while it downloads
/// (`docs/client/update.md` §"Updating", `BAYLEE_UPDATE_INTO`). Says where,
/// and the key to trust. The package joins the release after half a minute,
/// so a client started at once finds it a minute later, at a table by then.
#[test]
#[ignore = "serves a client under measurement"]
fn serves_a_release_of_real_size_to_a_client() {
    use base64::Engine as _;
    let origin = Origin::start();
    let bare = serde_json::json!([
        {"tag_name": format!("v{NEWER}"), "draft": false, "prerelease": true,
         "html_url": format!("{}/page/v{NEWER}", origin.base), "body": "", "assets": [],
         "published_at": support::published(Duration::ZERO)},
    ]);
    origin.file("/releases", bare.to_string().into_bytes());
    let public = base64::prelude::BASE64_STANDARD.encode(key().verifying_key());
    println!("BAYLEE_UPDATE_API={}/releases", origin.base);
    println!("BAYLEE_UPDATE_KEY={public}");
    println!("BAYLEE_UPDATE_VERSION={OLD}");
    std::thread::sleep(Duration::from_secs(30));
    origin.set_etag("\"with the package\"");
    publish_padded(&origin, 150 * 1024 * 1024);
    std::thread::sleep(Duration::from_mins(10));
}
