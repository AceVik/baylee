//! A signed feed on loopback. The production checker cannot take an origin.
use super::*;
use crate::{
    launch,
    plan::Os,
    sign::SigningKey,
    staging::{FIRST, Index, LINUX},
    support::{Answer, Stub},
};

struct Feed {
    server: Stub,
    checker: Checker,
    context: Context,
    staging: SigningKey,
    live: SigningKey,
    root: std::path::PathBuf,
}

impl Drop for Feed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Feed {
    fn new() -> Self {
        let server = Stub::start();
        let staging = SigningKey::from_bytes(&[33; 32]);
        let live = SigningKey::from_bytes(&[44; 32]);
        let pin = Pin::parse(&sign::public_text(&staging.verifying_key())).unwrap();
        let mut checker = Checker::staging(pin, FIRST, Arc::default());
        checker.api.clone_from(&server.base);
        let root = crate::support::scratch("staging-feed");
        let context = Context {
            current: FIRST.parse().unwrap(),
            target: LINUX.into(),
            install: Ok(Install {
                state: Some(root.join(staging::FOLDER).join("test")),
                os: Os::Linux,
                base: root.join("original"),
                program: "baylee-client".into(),
            }),
            keys: vec![live.verifying_key()],
            installs: Ok(()),
        };
        Self {
            server,
            checker,
            context,
            staging,
            live,
            root,
        }
    }

    fn package(&self, n: u64) -> (Index, Vec<u8>) {
        self.build(n, false)
    }

    fn build(&self, n: u64, harness: bool) -> (Index, Vec<u8>) {
        let version = staging::version(n, harness);
        let name = Package::name(&version, LINUX);
        let folder = name.strip_suffix(".tar.gz").unwrap();
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        for program in ["baylee-client", "baylee-runtime", "staging-version"] {
            let data = if program == "staging-version" {
                version.as_bytes()
            } else {
                b"x"
            };
            let mut header = tar::Header::new_gnu();
            header.set_size(u64::try_from(data.len()).unwrap());
            header.set_mode(0o755);
            header.set_cksum();
            tar.append_data(&mut header, format!("{folder}/{program}"), data)
                .unwrap();
        }
        let bytes = tar.into_inner().unwrap().finish().unwrap();
        let package = Package::sign(&version, LINUX, &bytes, &self.staging);
        (
            Index {
                version,
                commit: format!("{n:040x}"),
                published_at: Some(unix_now()),
                packages: vec![package],
            },
            bytes,
        )
    }

    fn serve(&self, index: Index, bytes: Vec<u8>) {
        self.server
            .route(&format!("/{}", index.packages[0].file), Answer::ok(bytes));
        self.server.route(
            "/index.json",
            Answer::ok(serde_json::to_vec(&index.sign(&self.staging).unwrap()).unwrap()),
        );
    }

    fn install(&self) -> &Install {
        self.context.install.as_ref().unwrap()
    }

    fn check(&mut self) -> Outcome {
        self.checker.run(&self.context)
    }
}

#[test]
fn an_old_index_warns_even_without_an_update() {
    let mut feed = Feed::new();
    let (mut index, bytes) = feed.package(3);
    index.published_at = Some(1);
    feed.context.current = index.version.parse().unwrap();
    feed.serve(index, bytes);
    let mut reports = Vec::new();
    let result = feed.checker.run_reporting(&feed.context, &mut |stage| {
        reports.push(stage);
        true
    });
    assert_eq!(result, Outcome::UpToDate);
    assert_eq!(reports, [Stage::OldStagingIndex(true)]);
}

#[test]
fn ordinary_and_filming_clients_reject_each_others_signed_index_before_recording_it() {
    for harness in [false, true] {
        let mut feed = Feed::new();
        feed.context.current = staging::version(0, harness).parse().unwrap();
        let page = if harness {
            "/index-harness.json"
        } else {
            "/index.json"
        };
        let (other, _) = feed.build(100, !harness);
        let signed = serde_json::to_vec(&other.sign(&feed.staging).unwrap()).unwrap();
        feed.server.route(page, Answer::ok(signed));
        assert!(matches!(feed.check(), Outcome::Unknown(_)));
        assert_eq!(feed.server.paths(), [page]);
        assert!(!feed.install().stage().join("staging-index.json").exists());
        let (own, bytes) = feed.build(2, harness);
        feed.server
            .route(&format!("/{}", own.packages[0].file), Answer::ok(bytes));
        feed.server.route(
            page,
            Answer::ok(serde_json::to_vec(&own.sign(&feed.staging).unwrap()).unwrap()),
        );
        assert!(matches!(feed.check(), Outcome::Staged { .. }));
        launch::activate(feed.install(), &staging::version(0, harness)).unwrap();
        let original = |dev| staging::version(0, dev).parse().unwrap();
        assert!(launch::newer_generation(feed.install(), &original(harness)).is_some());
        assert!(launch::newer_generation(feed.install(), &original(!harness)).is_none());
    }
}

#[test]
fn neither_channel_accepts_the_other_index_or_its_key() {
    let mut feed = Feed::new();
    let (index, _) = feed.package(1);
    let pin = feed.checker.staging.unwrap();
    for key in sign::trusted_keys() {
        assert!(Pin::parse(&sign::public_text(&key)).is_err());
    }
    let signed = index.clone().sign(&feed.staging).unwrap();
    let mut value = serde_json::to_value(&signed).unwrap();
    let mut live = Checker::new(format!("{}/index.json", feed.server.base), "1.0.0");
    feed.server.route(
        "/index.json",
        Answer::ok(serde_json::to_vec(&signed).unwrap()),
    );
    assert!(matches!(live.run(&feed.context), Outcome::Unknown(_)));
    let wrong = index.sign(&feed.live).unwrap();
    assert!(pin.verify(&serde_json::to_vec(&wrong).unwrap()).is_err());
    for (path, field) in [
        ("", "signature"),
        ("/index/packages/0", "signature"),
        ("/index", "commit"),
    ] {
        let mut missing = value.clone();
        missing
            .pointer_mut(path)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field)
            .unwrap();
        assert!(pin.verify(&serde_json::to_vec(&missing).unwrap()).is_err());
    }
    value["index"]["commit"] = "b".repeat(40).into();
    feed.server.route(
        "/index.json",
        Answer::ok(serde_json::to_vec(&value).unwrap()),
    );
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    assert_eq!(feed.server.paths(), ["/index.json", "/index.json"]);
}

#[test]
fn a_signed_inventory_cannot_vouch_for_wrong_live_or_short_bytes() {
    for case in ["wrong", "live", "short", "digest"] {
        let mut feed = Feed::new();
        let (mut index, mut bytes) = feed.package(1);
        let p = &mut index.packages[0];
        match case {
            "wrong" => p.signature = sign::sign(&feed.staging, b"wrong bytes"),
            "live" => p.signature = sign::sign(&feed.live, &bytes),
            "short" => bytes.truncate(bytes.len() / 2),
            _ => p.sha256 = "f".repeat(64),
        }
        feed.serve(index, bytes);
        let outcome = feed.check();
        assert!(
            matches!(outcome, Outcome::Available { .. }),
            "{case}: {outcome:?}"
        );
        assert!(apply::staged(feed.install()).is_none());
    }
}

#[test]
fn the_high_water_mark_survives_a_restart_and_an_absent_target() {
    let mut feed = Feed::new();
    feed.context.target = staging::MAC.into();
    let (index, bytes) = feed.package(12);
    feed.serve(index.clone(), bytes.clone());
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    feed.context.target = LINUX.into();
    let mut fresh = Checker::staging(feed.checker.staging.unwrap(), FIRST, Arc::default());
    fresh.api.clone_from(&feed.server.base);
    feed.checker = fresh;
    let (old, data) = feed.package(9);
    feed.serve(old, data);
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    let mut conflict = index.clone();
    conflict.commit = "d".repeat(40);
    feed.serve(conflict, bytes.clone());
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    assert_eq!(feed.server.count(), 3);
    feed.serve(index, bytes);
    assert!(matches!(feed.check(), Outcome::Staged { .. }));
    assert_eq!(
        launch::activate(feed.install(), FIRST).unwrap(),
        staging::version(12, false)
    );
    assert_ne!(
        launch::chosen(feed.install(), &staging::version(9, false).parse().unwrap()).unwrap(),
        feed.install().base.join("baylee-runtime")
    );
}

#[test]
fn play_stops_even_the_index_and_an_unwritable_installation_keeps_the_original() {
    let mut feed = Feed::new();
    let (index, bytes) = feed.package(1);
    feed.serve(index, bytes);
    feed.checker.control.behave(Manners::Hold);
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    assert_eq!(feed.server.count(), 0);
    feed.checker.control.behave(Manners::Free);
    // Block the actual write probe even when the tests run as root.
    fs::create_dir_all(feed.install().stage().join(".probe")).unwrap();
    assert!(matches!(
        feed.check(),
        Outcome::Available {
            why: Manual::NotWritable(_),
            ..
        }
    ));
    assert_eq!(feed.server.paths(), ["/index.json"]);
    assert!(apply::staged(feed.install()).is_none());
    // The launcher can also identify the original as administrator-owned.
    feed.context.install = Err(Unplaceable::ReadOnly);
    assert!(matches!(
        feed.check(),
        Outcome::Available {
            why: Manual::Unplaceable(Unplaceable::ReadOnly),
            ..
        }
    ));
    assert_eq!(feed.server.paths(), ["/index.json", "/index.json"]);
}

#[test]
fn a_torn_high_water_record_does_not_restore_an_older_offer() {
    let mut feed = Feed::new();
    let (index, bytes) = feed.package(3);
    feed.serve(index, bytes);
    fs::create_dir_all(feed.install().stage()).unwrap();
    fs::write(feed.install().stage().join("staging-index.json"), "{").unwrap();
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    assert_eq!(feed.server.paths(), ["/index.json"]);
    assert!(apply::staged(feed.install()).is_none());
}

#[test]
fn the_website_cannot_redirect_a_check() {
    let mut feed = Feed::new();
    feed.server.route(
        "/index.json",
        Answer {
            status: 302,
            headers: vec![("Location".into(), format!("{}/other", feed.server.base))],
            body: vec![],
        },
    );
    assert!(matches!(feed.check(), Outcome::Unknown(_)));
    assert_eq!(feed.server.paths(), ["/index.json"]);
}

#[test]
fn the_worker_holds_start_and_hints_at_the_table_and_asks_once_back_in_the_lobby() {
    use crate::{
        pace::Pace,
        service::{Command, Report, Service, Settings},
    };
    use std::time::Duration;
    let feed = Feed::new();
    let (index, bytes) = feed.package(15);
    feed.serve(index, bytes);
    let pin = feed.checker.staging.unwrap();
    let base = feed.server.base.clone();
    let service = Service::spawn(
        move |control| {
            let mut checker = Checker::staging(pin, FIRST, control);
            checker.api = base;
            checker
        },
        feed.context.clone(),
        Settings {
            check: true,
            install: false,
            parallel: false,
        },
        false,
        Pace {
            stands: Duration::from_millis(500),
            ..Pace::default()
        },
        Some(true),
    )
    .unwrap();
    let quiet = || {
        assert!(
            service
                .reports
                .recv_timeout(Duration::from_millis(100))
                .is_err()
        );
    };
    let check = || {
        let report = || {
            service
                .reports
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
        };
        assert!(matches!(report(), Report::Checking { .. }));
        assert_eq!(report(), Report::Stage(Stage::OldStagingIndex(false)));
        assert!(matches!(report(), Report::Stage(_)));
        assert!(matches!(report(), Report::Done(Outcome::Available { .. })));
    };
    let hint = |n| service.send(Command::Hint(staging::version(n, false).parse().unwrap()));
    service.behave(Manners::Quiet);
    hint(u64::MAX);
    service.send(Command::CheckNow);
    quiet();
    assert_eq!(feed.server.count(), 0);
    service.behave(Manners::Free);
    check();
    service.send(Command::Hint("1.0.0".parse().unwrap()));
    quiet();
    service.behave(Manners::Yield);
    hint(15);
    quiet();
    service.behave(Manners::Free);
    check();
    assert_eq!(feed.server.paths(), ["/index.json", "/index.json"]);
    service.quit();
}
