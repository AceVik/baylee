//! The whole updater against a stub of GitHub on the loopback: a releases
//! answer, an archive built and signed here with a test key, its checksum.
//! Check, download, verify, stage, apply "on exit", announce at the next
//! start; and each way it must refuse, with nothing changed.

mod support;

use baylee_update::apply::{self, Install};
use baylee_update::check::{Checker, Context, Manual, Outcome};
use baylee_update::pace::Pace;
use baylee_update::plan::{NEW, Os};
use baylee_update::progress::Stage;
use baylee_update::service::{Command, Report, Service, Settings};
use baylee_update::sign::{self, SigningKey, VerifyingKey};
use sha2::{Digest as _, Sha256};
use std::time::{Duration, Instant};
use support::{Answer, Stub, exe, expected, installed, published, snapshot};

const OLD: &str = "0.1.0-beta.2";
const NEWER: &str = "0.1.0-beta.3";
/// The fallback build of `Os::Linux`, for CPUs below the main line.
const FALLBACK: &str = "x86_64-unknown-linux-gnu-v2";

fn test_key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

fn stranger() -> SigningKey {
    SigningKey::from_bytes(&[9; 32])
}

/// How a release is published on the stub.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Publish {
    /// Authentic old release relabelled as the advertised newer version.
    WrongVersion,
    /// Authentic same-OS release for another CPU relabelled as this target.
    WrongArchitecture,
    /// Authentic main line archive relabelled as the fallback build's.
    MainLineAsFallback,
    /// Authentic fallback archive relabelled as the main line's.
    FallbackAsMainLine,
    /// The fallback build's own archive, under its own name.
    Fallback,
    /// Archive, `.sig` by the test key, `.sha256`.
    Signed,
    /// No `.sig` at all.
    Unsigned,
    /// Signed by a key the client does not trust.
    SignedByAStranger,
    /// Signed, then one byte of the archive changed and its checksum
    /// recomputed: someone who could replace both.
    Tampered,
    /// Signed, with a checksum of other bytes: a download cut short or
    /// mixed up.
    BadChecksum,
}

/// Serves a releases list with `NEWER` for `os` and its files.
fn publish(stub: &Stub, os: Os, how: Publish) {
    publish_as(stub, os, how, NEWER);
}

/// The list's `ETag`: another one for every list.
fn etag(how: Publish, newer: &str) -> String {
    format!("\"list-{newer}-{}\"", how as u8)
}

/// [`publish`], as `newer`.
fn publish_as(stub: &Stub, os: Os, how: Publish, newer: &str) {
    let named_for = match how {
        Publish::MainLineAsFallback | Publish::Fallback => FALLBACK,
        _ => support::target(os),
    };
    let name = baylee_update::release::archive_name(newer, named_for);
    let (_, mut bytes) = match how {
        Publish::WrongVersion => support::archive(os, OLD),
        Publish::WrongArchitecture => {
            support::archive_for_target(os, newer, "aarch64-unknown-linux-gnu")
        }
        Publish::FallbackAsMainLine | Publish::Fallback => {
            support::archive_for_target(os, newer, FALLBACK)
        }
        _ => support::archive(os, newer),
    };
    let signer = if how == Publish::SignedByAStranger {
        stranger()
    } else {
        test_key()
    };
    let signature = sign::sign(&signer, &bytes);
    if how == Publish::Tampered {
        let middle = bytes.len() / 2;
        bytes[middle] ^= 0x20;
    }
    let digest = if how == Publish::BadChecksum {
        sign::hex_of(&Sha256::digest(b"other bytes"))
    } else {
        sign::hex_of(&Sha256::digest(&bytes))
    };
    let mut assets = vec![serde_json::json!({
        "name": name, "size": bytes.len(),
        "browser_download_url": format!("{}/dl/{name}", stub.base),
    })];
    assets.push(serde_json::json!({
        "name": format!("{name}.sha256"), "size": 100,
        "browser_download_url": format!("{}/dl/{name}.sha256", stub.base),
    }));
    if how != Publish::Unsigned {
        assets.push(serde_json::json!({
            "name": format!("{name}.sig"), "size": 89,
            "browser_download_url": format!("{}/dl/{name}.sig", stub.base),
        }));
    }
    let releases = serde_json::json!([
        {"tag_name": format!("v{newer}"), "draft": false, "prerelease": true,
         "html_url": format!("{}/page/v{newer}", stub.base), "assets": assets},
        {"tag_name": format!("v{OLD}"), "draft": false, "prerelease": true,
         "html_url": format!("{}/page/v{OLD}", stub.base), "assets": []},
    ]);
    stub.route(
        "/releases",
        Answer {
            status: 200,
            headers: vec![("ETag".into(), etag(how, newer))],
            body: releases.to_string().into_bytes(),
        },
    );
    stub.route(&format!("/dl/{name}"), Answer::ok(bytes));
    stub.route(
        &format!("/dl/{name}.sha256"),
        Answer::ok(format!("{digest}  {name}\n")),
    );
    stub.route(&format!("/dl/{name}.sig"), Answer::ok(signature));
}

fn context(os: Os, install: &Install, keys: Vec<VerifyingKey>) -> Context {
    Context {
        current: semver::Version::parse(OLD).unwrap(),
        target: support::target(os).into(),
        install: Ok(install.clone()),
        keys,
        installs: Ok(()),
    }
}

fn api(stub: &Stub) -> String {
    format!("{}/releases", stub.base)
}

/// The whole path, per system: staged by a check, installed when the
/// client closes, announced once at the next start.
#[test]
fn a_signed_update_is_downloaded_verified_staged_and_installed_on_exit() {
    // The macOS bundle holds a symlink, which a Windows host makes only in
    // developer mode: there the bundle is left to the Mac and CI.
    let systems = [Os::Linux, Os::MacOs, Os::Windows];
    for os in systems
        .into_iter()
        .filter(|os| cfg!(unix) || *os != Os::MacOs)
    {
        let stub = Stub::start();
        publish(&stub, os, Publish::Signed);
        let (base, install, _) = installed(os, OLD, "e2e");
        let mut checker = Checker::new(api(&stub), OLD);
        let outcome = checker.run(&context(os, &install, vec![test_key().verifying_key()]));
        assert_eq!(
            outcome,
            Outcome::Staged {
                version: NEWER.into(),
                page: format!("{}/page/v{NEWER}", stub.base),
            },
            "{os:?}"
        );
        // Asked as the owner's design says.
        let (path, headers) = stub.seen.lock().unwrap()[0].clone();
        assert_eq!(path, "/releases");
        assert_eq!(headers["user-agent"], format!("Baylee/{OLD}"));
        assert_eq!(headers["accept"], "application/vnd.github+json");
        // Staged, not yet installed: the running client is untouched.
        assert!(install.stage().join(NEW).join(os.program()).exists());
        assert!(snapshot(&base).values().any(|v| v.contains(OLD)));
        // A second check finds it staged and downloads nothing again.
        let before = stub.count();
        let again = checker.run(&context(os, &install, vec![test_key().verifying_key()]));
        assert!(matches!(again, Outcome::Staged { .. }));
        assert_eq!(stub.count(), before + 1, "{os:?}: only the list was asked");
        assert_eq!(
            stub.seen.lock().unwrap()[before]
                .1
                .get("if-none-match")
                .map(String::as_str),
            Some(etag(Publish::Signed, NEWER).as_str())
        );
        // "Exit".
        let applied = apply::apply(&install, OLD).unwrap();
        assert_eq!(applied.to, NEWER);
        let shot = snapshot(&base);
        let program = match os {
            Os::MacOs => "Baylee.app/Contents/MacOS/baylee-client",
            Os::Windows => "baylee-client.exe",
            Os::Linux => "baylee-client",
        };
        assert!(shot[program].ends_with(NEWER), "{os:?}: {}", shot[program]);
        assert_eq!(shot["my-notes.txt"], "file 644 mine");
        if os == Os::MacOs {
            assert_eq!(
                shot["Baylee.app/Contents/MacOS/assets"],
                "link ../Resources/assets"
            );
        }
        // "Next start".
        assert_eq!(apply::recover(&install), apply::Recovery::Nothing);
        assert_eq!(apply::take_applied(&install).unwrap().to, NEWER);
        assert_eq!(apply::take_applied(&install), None);
    }
}

/// Every refusal leaves the installation as it was, nothing staged, and
/// the archive deleted; the player is linked to the release instead.
fn refused(how: Publish, keys: Vec<VerifyingKey>) -> Manual {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, how);
    let (base, install, old) = installed(os, OLD, "refused");
    let mut checker = Checker::new(api(&stub), OLD);
    let mut asking = context(os, &install, keys);
    if how == Publish::MainLineAsFallback {
        asking.target = FALLBACK.into();
    }
    let outcome = checker.run(&asking);
    let Outcome::Available { version, page, why } = outcome else {
        panic!("not refused: {outcome:?}");
    };
    assert_eq!(version, NEWER);
    assert_eq!(page, format!("{}/page/v{NEWER}", stub.base));
    assert_eq!(snapshot(&base), expected(&old));
    assert_eq!(apply::staged(&install), None);
    let left: Vec<_> = std::fs::read_dir(install.stage()).map_or_default(|d| {
        d.flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    });
    assert!(
        left.iter().all(|n| !n.ends_with(".tar.gz") && n != NEW),
        "left behind: {left:?}"
    );
    assert!(matches!(
        apply::apply(&install, OLD),
        Err(apply::ApplyError::NothingStaged)
    ));
    assert_eq!(snapshot(&base), expected(&old));
    why
}

#[test]
fn a_tampered_archive_is_refused_and_nothing_changes() {
    let why = refused(Publish::Tampered, vec![test_key().verifying_key()]);
    assert!(matches!(why, Manual::NotOurs(_)), "{why:?}");
}

/// The checksum is only a sanity check, but a failed one still refuses:
/// the signature is never even read.
#[test]
fn a_checksum_that_does_not_match_is_refused() {
    let why = refused(Publish::BadChecksum, vec![test_key().verifying_key()]);
    assert!(
        matches!(why, Manual::NotOurs(ref w) if w.contains("checksum")),
        "{why:?}"
    );
}

#[test]
fn an_archive_signed_by_another_key_is_refused() {
    let why = refused(Publish::SignedByAStranger, vec![test_key().verifying_key()]);
    assert!(matches!(why, Manual::NotOurs(_)), "{why:?}");
}

/// The client's own keys refuse the test key's signature: a release signed
/// with anything but the compiled key is never installed by a shipped
/// client.
#[test]
fn the_compiled_keys_refuse_the_test_key() {
    let why = refused(Publish::Signed, sign::trusted_keys());
    assert!(matches!(why, Manual::NotOurs(_)), "{why:?}");
}

#[test]
fn an_unsigned_release_is_only_linked_and_never_downloaded() {
    let why = refused(Publish::Unsigned, vec![test_key().verifying_key()]);
    assert_eq!(why, Manual::Unsigned);
}

/// A folder the player cannot write gets the link, and no download.
#[cfg(unix)]
#[test]
fn an_unwritable_installation_gets_the_link() {
    use std::os::unix::fs::PermissionsExt as _;
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (base, install, _) = installed(os, OLD, "unwritable-e2e");
    std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(base.join("probe"), "").is_ok() {
        let _ = std::fs::remove_file(base.join("probe"));
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o755)).unwrap();
        return; // root
    }
    let outcome =
        Checker::new(api(&stub), OLD).run(&context(os, &install, vec![test_key().verifying_key()]));
    std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(
            outcome,
            Outcome::Available {
                why: Manual::NotWritable(_),
                ..
            }
        ),
        "{outcome:?}"
    );
    assert_eq!(stub.paths(), vec!["/releases".to_owned()]);
}

/// A development build and a player who switched installing off are told,
/// and nothing is downloaded.
#[test]
fn a_dev_build_or_installing_off_checks_but_never_downloads() {
    for manual in [Manual::DevBuild, Manual::Off] {
        let os = Os::Linux;
        let stub = Stub::start();
        publish(&stub, os, Publish::Signed);
        let (_, install, _) = installed(os, OLD, "dev");
        let mut context = context(os, &install, vec![test_key().verifying_key()]);
        context.installs = Err(manual.clone());
        let outcome = Checker::new(api(&stub), OLD).run(&context);
        assert!(
            matches!(&outcome, Outcome::Available { why, .. } if *why == manual),
            "{outcome:?}"
        );
        assert_eq!(stub.paths(), vec!["/releases".to_owned()]);
    }
}

#[test]
fn an_up_to_date_client_downloads_nothing() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "uptodate");
    let mut context = context(os, &install, vec![test_key().verifying_key()]);
    context.current = semver::Version::parse(NEWER).unwrap();
    assert_eq!(
        Checker::new(api(&stub), NEWER).run(&context),
        Outcome::UpToDate
    );
    assert_eq!(stub.count(), 1);
}

/// GitHub's spent limit is waited out: the next check makes no request.
#[test]
fn a_spent_rate_limit_is_waited_out() {
    let stub = Stub::start();
    stub.route(
        "/releases",
        Answer {
            status: 403,
            headers: vec![
                ("x-ratelimit-remaining".into(), "0".into()),
                ("x-ratelimit-reset".into(), "99999999999".into()),
            ],
            body: br#"{"message":"API rate limit exceeded"}"#.to_vec(),
        },
    );
    let mut checker = Checker::new(api(&stub), OLD);
    assert!(matches!(
        checker.releases(),
        Err(baylee_update::check::CheckError::RateLimited(_))
    ));
    assert_eq!(stub.count(), 1);
    assert!(checker.releases().is_err());
    assert!(checker.releases().is_err());
    assert_eq!(stub.count(), 1, "asked again while the limit was spent");
}

/// Waits until `stub` has seen `n` requests, or a few seconds.
fn wait_for(stub: &Stub, n: usize) {
    for _ in 0..200 {
        if stub.count() >= n {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// With automatic checks off, no request at all: not at start, not when
/// the period comes round (here every 30 ms). Asked by the player, one.
#[test]
fn with_automatic_checks_off_no_request_is_made() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "off");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings {
            check: false,
            install: true,
            parallel: true,
        },
        false,
        Pace::every(Duration::from_millis(30)),
    )
    .unwrap();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(stub.count(), 0, "a request with automatic checks off");
    assert!(
        service.reports.try_recv().is_err(),
        "not even a check begun"
    );
    // The same service, asked: the stub was there all along.
    service.send(Command::CheckNow);
    let reports = until_done(&service);
    assert!(
        matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
        "{reports:?}"
    );
    assert!(stub.count() >= 1);
}

/// Every report of one check, up to and with its end.
fn until_done(service: &Service) -> Vec<Report> {
    let mut reports = Vec::new();
    loop {
        let report = service
            .reports
            .recv_timeout(Duration::from_secs(20))
            .expect("the check ends");
        let done = matches!(report, Report::Done(_));
        reports.push(report);
        if done {
            return reports;
        }
    }
}

/// A check that stages a release says so as it goes, in order: begun,
/// found (with the archive's size), the bytes as they arrive (never fewer
/// than before, the last of them the whole archive), verifying,
/// unpacking, and the end, staged.
#[test]
fn a_check_reports_each_stage_of_staging_in_order() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "progress");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings {
            check: true,
            install: true,
            parallel: true,
        },
        false,
        Pace::every(Duration::from_hours(1)),
    )
    .unwrap();
    let reports = until_done(&service);
    let mut stages = reports.iter();
    assert!(matches!(stages.next(), Some(Report::Checking { .. })));
    // What is offered comes first, before anything is fetched.
    let Some(Report::Stage(Stage::Offered(details))) = stages.next() else {
        panic!("offered first: {reports:?}");
    };
    assert_eq!(details.version, NEWER);
    assert_eq!(details.target, support::target(os));
    let Some(Report::Stage(Stage::Found {
        version,
        page,
        size,
    })) = stages.next()
    else {
        panic!("found first: {reports:?}");
    };
    assert_eq!(version, NEWER);
    assert_eq!(page, &format!("{}/page/v{NEWER}", stub.base));
    let readings: Vec<_> = reports
        .iter()
        .filter_map(|r| match r {
            Report::Stage(Stage::Downloading(t)) => Some(*t),
            _ => None,
        })
        .collect();
    assert!(readings.len() >= 2, "the start and the end: {readings:?}");
    assert_eq!(readings[0].received, 0);
    for pair in readings.windows(2) {
        assert!(pair[1].received >= pair[0].received, "monotone: {pair:?}");
    }
    for reading in &readings {
        assert_eq!(reading.total, *size);
    }
    let last = readings.last().unwrap();
    assert_eq!(last.received, *size, "the bytes add up to the archive");
    let rest: Vec<_> = reports
        .iter()
        .filter(|r| !matches!(r, Report::Stage(Stage::Downloading(_))))
        .skip(3)
        .collect();
    assert!(
        matches!(
            rest.as_slice(),
            [
                Report::Stage(Stage::Verifying),
                Report::Stage(Stage::Unpacking),
                Report::Done(Outcome::Staged { .. })
            ]
        ),
        "{rest:?}"
    );
    // Downloading lies between found and verifying.
    let at = |want: fn(&Report) -> bool| reports.iter().position(want).unwrap();
    let verifying = at(|r| matches!(r, Report::Stage(Stage::Verifying)));
    let first = at(|r| matches!(r, Report::Stage(Stage::Downloading(_))));
    let final_reading = reports
        .iter()
        .rposition(|r| matches!(r, Report::Stage(Stage::Downloading(_))))
        .unwrap();
    assert!(first == 3 && final_reading < verifying, "{reports:?}");
    assert_eq!(apply::staged(&install).unwrap().version, NEWER);
}

/// A release that is staged already, or only linked to, reports no stage
/// but what it offers: it begins, says what is there, and ends.
#[test]
fn a_check_with_nothing_to_download_reports_no_stage() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Unsigned);
    let (_, install, _) = installed(os, OLD, "no-stage");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings {
            check: true,
            install: true,
            parallel: true,
        },
        false,
        Pace::every(Duration::from_hours(1)),
    )
    .unwrap();
    let reports = until_done(&service);
    assert!(
        matches!(
            reports.as_slice(),
            [
                Report::Checking { .. },
                Report::Stage(Stage::Offered(_)),
                Report::Done(Outcome::Available {
                    why: Manual::Unsigned,
                    ..
                })
            ]
        ),
        "{reports:?}"
    );
}

/// The first check leaves as the service starts, not after a delay: the
/// stub sees the request within 3 s even on a loaded machine (it takes
/// milliseconds), and the report that it began says when.
#[test]
fn the_first_check_leaves_as_soon_as_the_service_starts() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Unsigned);
    let (_, install, _) = installed(os, OLD, "soon");
    let started = Instant::now();
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings {
            check: true,
            install: true,
            parallel: true,
        },
        false,
        Pace::every(Duration::from_hours(1)),
    )
    .unwrap();
    wait_for(&stub, 1);
    let seen = started.elapsed();
    assert_eq!(stub.count(), 1);
    assert!(
        seen < Duration::from_secs(3),
        "first request after {seen:?}"
    );
    let Ok(Report::Checking { at }) = service.reports.recv_timeout(Duration::from_secs(5)) else {
        panic!("a check begins");
    };
    assert!(at.duration_since(started) <= seen, "said before it asked");
}

/// A client that stops listening in the middle of a download stops it:
/// nothing is staged and no archive is left behind, only its part and the
/// part's record, which the next check resumes from.
#[test]
fn a_download_nobody_waits_for_stops() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "nobody");
    let mut checker = Checker::new(api(&stub), OLD);
    let mut said = Vec::new();
    let outcome = checker.run_reporting(
        &context(os, &install, vec![test_key().verifying_key()]),
        &mut |stage| {
            let downloading = matches!(stage, Stage::Downloading(_));
            said.push(stage);
            !downloading
        },
    );
    assert!(
        matches!(
            &outcome,
            Outcome::Available { why: Manual::Download(why), .. } if why.contains("nobody")
        ),
        "{outcome:?}"
    );
    assert_eq!(said.len(), 3, "offered, found and one reading: {said:?}");
    assert_eq!(apply::staged(&install), None);
    let left: Vec<_> = std::fs::read_dir(install.stage()).map_or_default(|d| {
        d.flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    });
    assert!(
        left.iter().all(|n| !n.ends_with(".tar.gz")),
        "no archive left behind: {left:?}"
    );
    assert!(left.iter().any(|n| n.ends_with(".tar.gz.part")), "{left:?}");
    assert!(
        left.iter().any(|n| n.ends_with(".tar.gz.part.json")),
        "{left:?}"
    );
    // The next check finishes it, and stages it.
    let again = checker.run(&context(os, &install, vec![test_key().verifying_key()]));
    assert!(matches!(again, Outcome::Staged { .. }), "{again:?}");
    let left: Vec<_> = std::fs::read_dir(install.stage()).map_or_default(|d| {
        d.flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    });
    assert!(left.iter().all(|n| !n.contains(".part")), "{left:?}");
}

/// On: at start, and again every period, the second time with the `ETag`.
#[test]
fn with_automatic_checks_on_it_asks_at_start_and_every_period() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Unsigned);
    let (_, install, _) = installed(os, OLD, "on");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings {
            check: true,
            install: true,
            parallel: true,
        },
        false,
        Pace::every(Duration::from_millis(100)),
    )
    .unwrap();
    wait_for(&stub, 2);
    let seen = stub.seen.lock().unwrap().clone();
    assert!(seen.len() >= 2, "{seen:?}");
    assert_eq!(seen[0].1.get("if-none-match"), None);
    assert_eq!(
        seen[1].1.get("if-none-match").map(String::as_str),
        Some(etag(Publish::Unsigned, NEWER).as_str())
    );
    // Switched off while running: the period no longer asks.
    service.send(Command::Settings(Settings {
        check: false,
        install: true,
        parallel: true,
    }));
    std::thread::sleep(Duration::from_millis(150));
    let settled = stub.count();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(
        stub.count(),
        settled,
        "asked again after being switched off"
    );
    drop(service);
}

#[test]
fn authentic_signatures_cannot_relabel_a_version_or_architecture() {
    for how in [
        Publish::WrongVersion,
        Publish::WrongArchitecture,
        Publish::MainLineAsFallback,
        Publish::FallbackAsMainLine,
    ] {
        let why = refused(how, vec![test_key().verifying_key()]);
        assert!(
            matches!(why, Manual::NotOurs(ref reason) if reason.contains("version/target")),
            "{why:?}"
        );
    }
}

/// The fallback build updates like any other, from its own archive: its name and
/// the signed folder inside both carry the variant.
#[test]
fn a_fallback_build_stages_its_own_archive() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Fallback);
    let (_, install, _) = installed(os, OLD, "fallback");
    let mut asking = context(os, &install, vec![test_key().verifying_key()]);
    asking.target = FALLBACK.into();
    let outcome = Checker::new(api(&stub), OLD).run(&asking);
    assert!(apply::staged(&install).is_some(), "{outcome:?}");
}

/// The usual schedule, a minute taking 50 ms.
fn quick_pace() -> Pace {
    let minutes = |n: u64| Duration::from_millis(50 * n);
    Pace {
        every: Duration::from_hours(1),
        first: [minutes(1), minutes(1), minutes(2)],
        steady: (minutes(2), minutes(3)),
        slow: minutes(10),
        slow_after: Duration::from_mins(1),
        lasts: Duration::from_hours(1),
        stands: minutes(1),
        most: usize::MAX,
    }
}

fn hint(version: &str) -> Command {
    Command::Hint(semver::Version::parse(version).unwrap())
}

/// A list whose newest release was published now and holds only `assets`.
fn publish_list(stub: &Stub, tag: &str, assets: &[&str]) {
    publish_list_at(stub, tag, assets, Some(&published(Duration::ZERO)));
}

fn publish_list_at(stub: &Stub, tag: &str, assets: &[&str], at: Option<&str>) {
    let assets: Vec<_> = assets
        .iter()
        .map(|name| {
            serde_json::json!({"name": name, "size": 1,
                "browser_download_url": format!("{}/dl/{name}", stub.base)})
        })
        .collect();
    let list = serde_json::json!([{"tag_name": tag, "draft": false, "prerelease": true,
        "html_url": format!("{}/page", stub.base), "assets": assets,
        "published_at": at}]);
    stub.route("/releases", Answer::ok(list.to_string()));
}

/// The gateway is newer, the release follows: nothing at first, then a
/// release for other platforms only, then this one's package. The client says
/// what it waits for, asks again and again, and stages it by itself.
#[test]
fn a_hint_before_the_release_brings_the_update_as_soon_as_it_is_there() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish_list(&stub, &format!("v{OLD}"), &[]);
    let (_, install, _) = installed(os, OLD, "hint");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings::default(),
        false,
        quick_pace(),
    )
    .unwrap();
    let first = until_done(&service);
    assert_eq!(first.last(), Some(&Report::Done(Outcome::UpToDate)));
    service.send(hint(NEWER));
    let looked = until_done(&service);
    assert_eq!(looked[0], Report::Expecting(Some(NEWER.into())));
    assert_eq!(looked.last(), Some(&Report::Done(Outcome::UpToDate)));
    // The release appears, with another platform's package only.
    let other = baylee_update::release::archive_name(NEWER, "aarch64-apple-darwin");
    publish_list(&stub, &format!("v{NEWER}"), &[&other]);
    let preparing = Report::Done(Outcome::Preparing {
        version: NEWER.into(),
    });
    let waits = (0..5).any(|_| until_done(&service).last() == Some(&preparing));
    assert!(
        waits,
        "a release without this platform's package is not there"
    );
    publish(&stub, os, Publish::Signed);
    let mut seen = Vec::new();
    for _ in 0..5 {
        seen.extend(until_done(&service));
        if matches!(seen.last(), Some(Report::Done(Outcome::Staged { .. }))) {
            assert!(seen.contains(&Report::Expecting(None)), "{seen:?}");
            // Met: the same word again is no reason to look.
            let settled = stub.count();
            service.send(hint(NEWER));
            std::thread::sleep(Duration::from_millis(300));
            assert_eq!(stub.count(), settled);
            return;
        }
    }
    panic!("never staged: {seen:?}");
}

/// A release seen without this platform's package is awaited without any
/// gateway's word.
#[test]
fn a_release_without_this_platform_is_awaited_by_itself() {
    let os = Os::Linux;
    let stub = Stub::start();
    let other = baylee_update::release::archive_name(NEWER, "aarch64-apple-darwin");
    publish_list(&stub, &format!("v{NEWER}"), &[&other]);
    let (_, install, _) = installed(os, OLD, "platform");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings::default(),
        false,
        quick_pace(),
    )
    .unwrap();
    let reports = until_done(&service);
    assert!(
        reports.contains(&Report::Expecting(Some(NEWER.into()))),
        "{reports:?}"
    );
    wait_for(&stub, 4);
    assert!(stub.count() >= 4, "it asks again soon");
}

/// Switched off, a gateway's word makes no request; switched on, the word
/// heard meanwhile counts.
#[test]
fn a_hint_with_checks_off_makes_no_request() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "hint-off");
    let off = Settings {
        check: false,
        ..Settings::default()
    };
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        off,
        false,
        quick_pace(),
    )
    .unwrap();
    service.send(hint(NEWER));
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(stub.count(), 0);
    assert!(service.reports.try_recv().is_err(), "and says nothing");
    service.send(Command::Settings(Settings::default()));
    let reports = until_done(&service);
    assert!(
        matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
        "{reports:?}"
    );
}

/// GitHub's spent limit outlasts every word a gateway says.
#[test]
fn a_hint_waits_out_a_spent_limit() {
    let os = Os::Linux;
    let stub = Stub::start();
    stub.route(
        "/releases",
        Answer {
            status: 429,
            headers: vec![("retry-after".into(), "2".into())],
            body: Vec::new(),
        },
    );
    let (_, install, _) = installed(os, OLD, "hint-limit");
    let service = Service::start(
        api(&stub),
        context(os, &install, vec![test_key().verifying_key()]),
        Settings::default(),
        false,
        quick_pace(),
    )
    .unwrap();
    let begun = Instant::now();
    until_done(&service);
    publish(&stub, os, Publish::Signed);
    service.send(hint(NEWER));
    let mut reports = until_done(&service);
    if !matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))) {
        reports = until_done(&service);
    }
    assert!(
        matches!(reports.last(), Some(Report::Done(Outcome::Staged { .. }))),
        "{reports:?}"
    );
    assert!(begun.elapsed() >= Duration::from_millis(1900));
}

/// How often the archive itself was asked for.
fn archives(stub: &Stub) -> usize {
    let paths = stub.paths();
    let whole = |path: &&String| path.contains("/dl/") && path.ends_with(".tar.gz");
    paths.iter().filter(whole).count()
}

/// The archive arrived and the disk is too full to unpack it: it stays, and is
/// neither fetched nor read again until there is room, then installed as it
/// lies there.
#[test]
fn an_archive_without_room_to_unpack_is_kept_and_never_fetched_again() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static FREE: AtomicU64 = AtomicU64::new(0);
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "no-room");
    let asking = context(os, &install, vec![test_key().verifying_key()]);
    let client = || {
        let mut checker = Checker::new(api(&stub), OLD);
        checker.free_as(|_| Some(FREE.load(Ordering::SeqCst)));
        checker
    };
    let no_room = |outcome: Outcome| {
        assert!(
            matches!(
                outcome,
                Outcome::Available {
                    why: Manual::NoSpace { free: 0, .. },
                    ..
                }
            ),
            "{outcome:?}"
        );
    };
    let mut checker = client();
    no_room(checker.run(&asking));
    let asked = stub.count();
    for looks in 1..=5 {
        no_room(checker.run(&asking));
        assert_eq!(stub.count(), asked + looks, "the list and nothing else");
    }
    // Nor by a client started again, which has to read it once more.
    let mut checker = client();
    no_room(checker.run(&asking));
    assert_eq!(archives(&stub), 1);
    FREE.store(u64::MAX, Ordering::SeqCst);
    let outcome = checker.run(&asking);
    assert!(matches!(outcome, Outcome::Staged { .. }), "{outcome:?}");
    assert_eq!(archives(&stub), 1);
    let name = baylee_update::release::archive_name(NEWER, support::target(os));
    assert!(!install.stage().join(name).exists(), "it is used up");
}

/// What lies there is verified again before it is used.
#[test]
fn a_kept_archive_that_changed_on_the_disk_is_fetched_anew() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "kept-changed");
    let asking = context(os, &install, vec![test_key().verifying_key()]);
    let mut checker = Checker::new(api(&stub), OLD);
    checker.free_as(|_| Some(0));
    checker.run(&asking);
    let name = baylee_update::release::archive_name(NEWER, support::target(os));
    let kept = install.stage().join(name);
    let mut bytes = std::fs::read(&kept).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(&kept, bytes).unwrap();
    let mut checker = Checker::new(api(&stub), OLD);
    let outcome = checker.run(&asking);
    assert!(
        matches!(
            &outcome,
            Outcome::Available {
                why: Manual::Download(_),
                ..
            }
        ),
        "{outcome:?}"
    );
    assert_eq!(apply::staged(&install), None);
    let outcome = checker.run(&asking);
    assert!(matches!(outcome, Outcome::Staged { .. }), "{outcome:?}");
    assert_eq!(archives(&stub), 2);
}

/// A refused archive is not fetched again by the next look, nor by a client
/// started again, only when the player asks or the release has another one.
#[test]
fn a_refused_archive_is_remembered() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Tampered);
    let (_, install, _) = installed(os, OLD, "refused-again");
    let asking = context(os, &install, vec![test_key().verifying_key()]);
    let mut checker = Checker::new(api(&stub), OLD);
    let refused = |outcome: Outcome| {
        assert!(
            matches!(
                &outcome,
                Outcome::Available {
                    why: Manual::NotOurs(_),
                    ..
                }
            ),
            "{outcome:?}"
        );
    };
    for _ in 0..3 {
        refused(checker.run(&asking));
    }
    refused(Checker::new(api(&stub), OLD).run(&asking));
    assert_eq!(archives(&stub), 1);
    checker.insist(true);
    refused(checker.run(&asking));
    assert_eq!(archives(&stub), 2);
    checker.insist(false);
    refused(checker.run(&asking));
    assert_eq!(archives(&stub), 2);
    // The next release is another archive.
    publish_as(&stub, os, Publish::Signed, "0.1.0-beta.4");
    let outcome = checker.run(&asking);
    assert!(matches!(outcome, Outcome::Staged { .. }), "{outcome:?}");
}

/// A gateway names a version nobody ever publishes, and the release that is
/// there cannot be installed: the client goes on looking, and has the archive
/// once.
#[test]
fn a_version_nobody_publishes_does_not_have_the_last_one_fetched_again() {
    let os = Os::Linux;
    for how in [Publish::Tampered, Publish::WrongVersion] {
        let stub = Stub::start();
        publish(&stub, os, how);
        let (_, install, _) = installed(os, OLD, "never-published");
        let service = Service::start(
            api(&stub),
            context(os, &install, vec![test_key().verifying_key()]),
            Settings::default(),
            false,
            quick_pace(),
        )
        .unwrap();
        service.send(hint("9.0.0"));
        let lists = || stub.paths().iter().filter(|p| *p == "/releases").count();
        let end = Instant::now() + Duration::from_secs(30);
        while lists() < 6 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(lists() >= 6, "it still looks for the one that was named");
        assert_eq!(archives(&stub), 1);
    }
}

/// An older package that is staged stays until the newer one is complete, and
/// the exit installs it meanwhile.
#[test]
fn a_newer_release_takes_the_older_packages_place_only_when_it_is_whole() {
    let os = Os::Linux;
    let stub = Stub::start();
    publish(&stub, os, Publish::Signed);
    let (_, install, _) = installed(os, OLD, "older-stays");
    let asking = context(os, &install, vec![test_key().verifying_key()]);
    let mut checker = Checker::new(api(&stub), OLD);
    checker.run(&asking);
    let staged = apply::staged(&install).expect("the older one");
    assert_eq!(staged.version, NEWER);
    let program = exe(os, &install.stage().join(NEW));
    let older = std::fs::read(&program).unwrap();
    for how in [Publish::Tampered, Publish::WrongVersion, Publish::Unsigned] {
        publish_as(&stub, os, how, "0.1.0-beta.4");
        checker.insist(true);
        let outcome = checker.run(&asking);
        assert!(matches!(outcome, Outcome::Available { .. }), "{outcome:?}");
        assert_eq!(apply::staged(&install), Some(staged.clone()));
        assert_eq!(std::fs::read(&program).unwrap(), older);
    }
    publish_as(&stub, os, Publish::Signed, "0.1.0-beta.4");
    let outcome = checker.run(&asking);
    assert!(matches!(outcome, Outcome::Staged { .. }), "{outcome:?}");
    assert_eq!(apply::staged(&install).unwrap().version, "0.1.0-beta.4");
    assert_ne!(std::fs::read(&program).unwrap(), older);
}

/// A release without this platform's package is awaited for a day. After that,
/// and where nothing says when it was published, it is a link as before.
#[test]
fn a_package_that_never_follows_is_a_link_after_a_day() {
    let os = Os::Linux;
    let stub = Stub::start();
    let (_, install, _) = installed(os, OLD, "never-follows");
    let asking = context(os, &install, vec![test_key().verifying_key()]);
    let mut checker = Checker::new(api(&stub), OLD);
    let hours = |hours| published(Duration::from_hours(hours));
    for (at, awaited) in [
        (Some(hours(0)), true),
        (Some(hours(23)), true),
        (Some(hours(25)), false),
        (Some(hours(24 * 90)), false),
        (Some("yesterday".to_owned()), false),
        (None, false),
    ] {
        publish_list_at(&stub, &format!("v{NEWER}"), &[], at.as_deref());
        let outcome = checker.run(&asking);
        let expected = if awaited {
            Outcome::Preparing {
                version: NEWER.into(),
            }
        } else {
            Outcome::Available {
                version: NEWER.into(),
                page: format!("{}/page", stub.base),
                why: Manual::NoArchive,
            }
        };
        assert_eq!(outcome, expected, "{at:?}");
    }
}
