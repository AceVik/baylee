//! What the gateway has done by others for an administrator: a restart and a
//! backup by the helper of a server (`baylee-orders`, played here by a thread),
//! and that where there is none the page says so and nothing is tried
//! (`docs/protocol/orders.md` §"More of the administration from the client").
//! What its supervisor does is in `e2e_administration_versions`.

use crate::e2e_administration_settings::{Desk, name};
use baylee_companions::order::{Answer, Order, Refused, Restarts, Taken, What};
use central_api::wire::GatewayOrder;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Takes the orders in a directory and answers each with what a test set.
pub(crate) struct Helper {
    pub(crate) dir: tempfile::TempDir,
    says: Arc<Mutex<Option<Refused>>>,
    took: Arc<Mutex<Vec<What>>>,
    over: Arc<AtomicBool>,
}

impl Helper {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        for name in ["in", "out"] {
            std::fs::create_dir(dir.path().join(name)).expect("one");
        }
        let (orders, answers) = (dir.path().join("in"), dir.path().join("out"));
        Self::between(dir, orders, answers)
    }

    /// A supervisor, which takes and answers them in its run directory.
    pub(crate) fn supervisor() -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        let run = dir.path().to_owned();
        Self::between(dir, run.clone(), run)
    }

    fn between(dir: tempfile::TempDir, orders: PathBuf, answers: PathBuf) -> Self {
        let it = Self {
            dir,
            says: Arc::default(),
            took: Arc::default(),
            over: Arc::default(),
        };
        let (says, took, over) = (it.says.clone(), it.took.clone(), it.over.clone());
        std::thread::spawn(move || {
            while !over.load(Ordering::Relaxed) {
                if let Taken::Order(Order { id, what }) = Order::take(&orders) {
                    took.lock().expect("the list").push(what);
                    let refused = *says.lock().expect("the answer");
                    let _ = Answer { id, refused }.put(&answers);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        it
    }

    pub(crate) fn says(&self, refused: Option<Refused>) {
        *self.says.lock().expect("the answer") = refused;
    }

    pub(crate) fn took(&self) -> Vec<What> {
        std::mem::take(&mut *self.took.lock().expect("the list"))
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
    }
}

fn desk(label: &str, dir: &Path) -> Desk {
    Desk::new(label, &[("BAYLEE_HOST_ORDERS", dir.display().to_string())])
}

pub(crate) fn hands(desk: &Desk) -> Value {
    let admin = desk.house.admin();
    desk.house.read(&admin, "/manage/server?hours=1")["hands"].clone()
}

pub(crate) fn restart(part: &str) -> GatewayOrder {
    GatewayOrder::RestartPart { part: name(part) }
}

#[test]
fn a_server_s_helper_restarts_and_backs_up_and_its_refusal_is_shown() {
    let helper = Helper::new();
    let desk = desk("administration_helper", helper.dir.path());
    assert_eq!(
        hands(&desk),
        json!({
            "restarts": ["agent", "gateway"],
            "waits": false,
            "updates": false,
            "backup": true,
            "backup_unit": null,
            "backup_awaited": true,
            "backup_since": null,
            "running": 0,
            "waited_for": 0,
            "refused": null,
        })
    );
    for (order, what) in [
        (
            restart("agent"),
            What::Restart {
                part: Restarts::Agent,
            },
        ),
        (
            restart("gateway"),
            What::Restart {
                part: Restarts::Gateway,
            },
        ),
        (GatewayOrder::StartBackup {}, What::Backup),
    ] {
        let (status, said) = desk.give(&order);
        assert_eq!(status, 204, "{said}");
        assert_eq!(helper.took(), [what]);
    }

    // Why not, to whoever ordered and to whoever looks.
    for (refused, status) in [
        (Refused::Games, 409),
        (Refused::Busy, 409),
        (Refused::Often, 429),
        (Refused::Disk, 503),
        (Refused::Unknown, 404),
    ] {
        helper.says(Some(refused));
        let (came, said) = desk.give(&restart("gateway"));
        assert_eq!(came, status, "{said}");
        let shown = &hands(&desk)["refused"];
        assert_eq!(shown["order"], "restart_part");
        assert_eq!(shown["why"], json!(refused));
        assert!(shown["at"].is_string());
    }
    helper.says(None);
    assert_eq!(desk.give(&GatewayOrder::StartBackup {}).0, 204);
    assert_eq!(hands(&desk)["refused"], Value::Null);

    let lines = |done: &str| {
        desk.house.gw.scalar(&format!(
            "SELECT count(*) FROM audit WHERE action IN ('part.restart', 'backup.start') AND done IS {done}"
        ))
    };
    assert_eq!((lines("TRUE"), lines("FALSE")), (4, 5));

    // Of no part it knows, and what only a supervisor does.
    helper.took();
    let version = || name("0.5.6");
    for order in [
        restart("sshd"),
        GatewayOrder::LookForUpdate {},
        GatewayOrder::GoBack { version: version() },
        GatewayOrder::InstallUpdate { version: version() },
    ] {
        let (status, said) = desk.give(&order);
        assert_eq!(status, 404, "{said}");
    }
    assert_eq!(helper.took(), []);
}

/// How the server's own backup stands is its helper's to say: the gateway asks
/// systemd nothing.
#[test]
fn how_the_backup_stands_is_read_from_what_the_helper_wrote() {
    let helper = Helper::new();
    let desk = desk("administration_helper_backup", helper.dir.path());
    let admin = desk.house.admin();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock")
        .as_secs();
    // Until its helper has looked for the first time nothing is known, which is
    // not the same as that nobody makes any.
    let server = desk.house.read(&admin, "/manage/server?hours=1");
    let today = desk.house.read(&admin, "/manage/today");
    assert_eq!(server["hands"]["backup_awaited"], true);
    assert_eq!(today["backup_awaited"], true);
    assert_eq!(server["hands"]["backup_unit"], Value::Null);
    assert_eq!(server["hands"]["backup"], true, "it can be asked for one");

    let shows = |told: Value| {
        let path = helper.dir.path().join("out/backup.json");
        std::fs::write(path, told.to_string()).expect("it is told");
        let server = desk.house.read(&admin, "/manage/server?hours=1");
        let today = desk.house.read(&admin, "/manage/today");
        assert_eq!(server["backup"], today["backup"]);
        assert_eq!(server["hands"]["backup_awaited"], false);
        assert_eq!(today["backup_awaited"], false);
        (server, today["backups"].clone())
    };
    let (server, told_of) = shows(json!({
        "at": now, "unit": true, "since": now - 5, "ended": now - 3600, "ok": false,
        "secs": 40, "good": now - 7200,
    }));
    assert_eq!(told_of, true);
    assert_eq!(server["hands"]["backup"], true);
    assert_eq!(server["hands"]["backup_unit"], true);
    assert!(server["hands"]["backup_since"].is_string());
    let last = &server["backup"];
    assert_eq!((&last["ok"], &last["secs"]), (&json!(false), &json!(40)));
    assert!(last["good_at"].as_str() < last["at"].as_str());

    // A server without one offers none.
    let (server, told_of) = shows(json!({"at": now, "unit": false}));
    assert_eq!(told_of, false);
    assert_eq!(server["backup"], Value::Null);
    assert_eq!(server["hands"]["backup"], false);
    assert_eq!(server["hands"]["backup_unit"], false);
    assert_eq!(server["hands"]["restarts"], json!(["agent", "gateway"]));
    let (status, said) = desk.give(&GatewayOrder::StartBackup {});
    assert_eq!(status, 404, "{said}");
    assert_eq!(helper.took(), [], "nobody was asked");
}

/// Two orders at once: one is carried out, and the other hears that.
#[test]
fn one_order_is_carried_out_at_a_time() {
    // A directory nobody looks into: the first order waits for its answer.
    let dir = tempfile::tempdir().expect("a directory");
    for name in ["in", "out"] {
        std::fs::create_dir(dir.path().join(name)).expect("one");
    }
    let desk = desk("administration_helper_away", dir.path());
    let put = dir.path().join("in/order.json");
    std::thread::scope(|scope| {
        let first = scope.spawn(|| desk.give(&GatewayOrder::StartBackup {}));
        while !put.exists() {
            std::thread::sleep(Duration::from_millis(20));
        }
        let (status, said) = desk.give(&restart("agent"));
        assert_eq!(status, 409, "{said}");
        let (status, said) = first.join().expect("an answer");
        assert_eq!(status, 503, "{said}");
    });
    assert!(!put.exists(), "nobody carries it out later");
    assert_eq!(hands(&desk)["refused"]["why"], "silent");
}

/// A gateway whose programs nobody starts for it says so, and tries nothing.
#[test]
fn without_anybody_to_do_it_there_is_nothing_to_order() {
    let gone = tempfile::tempdir().expect("a directory");
    let missing = gone.path().join("never-set-up");
    for (label, env) in [
        ("administration_no_helper", vec![]),
        (
            "administration_helper_not_there",
            vec![("BAYLEE_HOST_ORDERS", missing.display().to_string())],
        ),
    ] {
        let desk = Desk::new(label, &env);
        let shown = hands(&desk);
        assert_eq!(shown["restarts"], json!([]), "{label}");
        assert_eq!(shown["backup"], false, "{label}");
        for order in [
            restart("agent"),
            restart("gateway"),
            GatewayOrder::StartBackup {},
        ] {
            assert_eq!(desk.give(&order).0, 404, "{label}");
        }
        assert!(!missing.exists());
    }
}
