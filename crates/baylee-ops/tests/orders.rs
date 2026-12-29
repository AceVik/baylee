//! `baylee-orders` with every command that would touch a server stood in for:
//! what the gateway's user may leave where orders are put, when a restart is
//! made and in which order, and that nobody gets more than so many an hour.

#![cfg(unix)]

use serde_json::{Value, json};
use std::os::unix::fs::{MetadataExt as _, symlink};
use std::path::PathBuf;

#[path = "support/native_command.rs"]
mod native_command;

const RESTART: &str = r#"{"id":"1","what":{"restart":{"part":"gateway"}}}"#;
const AGENT: &str = r#"{"id":"1","what":{"restart":{"part":"agent"}}}"#;
const REVISION: &str = "257eed7a28df650934f50d4ff2557933d25ad713";
const BACKUP: &str = r#"{"id":"1","what":"backup"}"#;

/// A machine with a gateway nobody plays at.
struct Machine {
    dir: tempfile::TempDir,
    state: Value,
}

impl Machine {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let it = Self {
            dir,
            state: json!({"hour": 4, "health": [0, 0], "admission": "held"}),
        };
        for name in ["run/in", "run/out", "state", "etc", "stubs", "opt"] {
            std::fs::create_dir_all(it.at(name)).unwrap();
        }
        std::fs::write(
            it.at("etc/gateway.env"),
            format!(
                "BAYLEE_UNIX_SOCKET=/run/baylee/gateway.sock\nBAYLEE_ADMISSION_HOLD={}\n",
                it.at("run/admission-hold").display()
            ),
        )
        .unwrap();
        native_command::install(&it.at("stubs"), &["curl", "systemctl", "logger"]);
        it
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn put(&self, text: &str) {
        std::fs::write(self.at("run/in/order.json"), text).unwrap();
    }

    fn command(&self) -> std::process::Command {
        std::fs::write(self.at("fake.json"), self.state.to_string()).unwrap();
        let path = format!(
            "{}:{}",
            self.at("stubs").display(),
            std::env::var("PATH").unwrap()
        );
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_baylee-orders"));
        command
            .env("PATH", path)
            .env("OPS_FAKE_CALLS", self.at("calls"))
            .env("OPS_FAKE_STATE", self.at("fake.json"))
            .env_remove("OPS_FAKE_HEALTH")
            .env("BAYLEE_REBOOT_RUN", self.at("run"))
            .env("BAYLEE_ORDERS_QUICK", "1")
            .env("BAYLEE_ORDERS_RUN", self.at("run"))
            .env("BAYLEE_ORDERS_STATE", self.at("state"))
            .env("BAYLEE_ORDERS_ETC", self.at("etc"))
            .env("BAYLEE_ORDERS_DEPLOY_LOCK", self.at("opt/lock"))
            .env("BAYLEE_ORDERS_BACKUP_LOCK", self.at("opt/backup.lock"));
        command
    }

    /// Runs it once; what it answered and which commands it ran.
    fn runs(&self) -> (Value, Vec<String>) {
        self.runs_as(self.command())
    }

    fn runs_as(&self, mut command: std::process::Command) -> (Value, Vec<String>) {
        let _ = std::fs::remove_file(self.at("calls"));
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(
            std::fs::symlink_metadata(self.at("run/in/order.json")).is_err(),
            "whatever lay there is gone"
        );
        let answer = std::fs::read(self.at("run/out/answer.json")).ok();
        let _ = std::fs::remove_file(self.at("run/out/answer.json"));
        let calls = std::fs::read_to_string(self.at("calls")).unwrap_or_default();
        (
            answer.map_or(Value::Null, |bytes| serde_json::from_slice(&bytes).unwrap()),
            calls
                .lines()
                .filter(|line| line.starts_with("systemctl"))
                .map(str::to_owned)
                .collect(),
        )
    }

    /// The same for `order`; nothing where it answered nothing.
    fn on(&self, order: &str) -> (Value, Vec<String>) {
        self.put(order);
        self.runs()
    }

    fn held(&self) -> bool {
        self.at("run/admission-hold").exists()
    }
}

fn no(why: &str) -> Value {
    json!({"id": "1", "refused": why})
}

fn yes() -> Value {
    json!({"id": "1", "refused": null})
}

#[test]
fn an_idle_gateway_is_started_anew_and_an_agent_within_a_stopped_one() {
    let machine = Machine::new();
    assert_eq!(
        machine.on(RESTART),
        (yes(), vec!["systemctl restart baylee-gateway".into()])
    );
    assert!(!machine.held(), "admission is open again");
    assert_eq!(
        machine.on(AGENT),
        (
            yes(),
            vec![
                "systemctl stop baylee-gateway".into(),
                "systemctl restart baylee-agent".into(),
                "systemctl start baylee-gateway".into(),
            ]
        )
    );
    assert!(!machine.held());
}

#[test]
fn a_restart_that_would_end_a_game_or_a_waiting_table_is_not_made() {
    for health in [json!([1, 0]), json!([0, 1])] {
        let mut machine = Machine::new();
        machine.state["health"] = health;
        assert_eq!(machine.on(RESTART), (no("games"), vec![]));
        assert!(!machine.held());
    }
    // One that began between the first look and the hold.
    let mut machine = Machine::new();
    machine.state["health_after_hold"] = json!([1, 0]);
    assert_eq!(machine.on(RESTART), (no("games"), vec![]));
    assert!(!machine.held());
    // Nobody knows.
    let mut machine = Machine::new();
    machine.state["health"] = Value::Null;
    assert_eq!(machine.on(RESTART), (no("games"), vec![]));
    // A gateway that does not heed the hold.
    let mut machine = Machine::new();
    machine.state["admission"] = json!("open");
    assert_eq!(machine.on(RESTART), (no("games"), vec![]));
    assert!(!machine.held());
}

/// The rule of a deploy and a reboot: every game kept, on an engine that will
/// be there, and no language model at a table.
#[test]
fn games_the_gateway_keeps_are_no_reason_where_a_deploy_keeps_them_too() {
    let kept = json!({"kept": 2, "bridged": 0, "engine_revisions": [REVISION]});
    let deployed = |machine: &Machine, keeps: &str| {
        std::fs::write(machine.at("opt/deployed"), REVISION).unwrap();
        std::fs::write(
            machine.at("etc/deploy.env"),
            format!("BAYLEE_DEPLOY_KEEP_GAMES={keeps}\n"),
        )
        .unwrap();
    };
    let mut machine = Machine::new();
    machine.state["health"] = json!([2, 0]);
    machine.state["all"] = json!(2);
    machine.state["games"] = kept.clone();
    deployed(&machine, "1");
    assert_eq!(machine.on(RESTART).0, yes());
    deployed(&machine, "0");
    assert_eq!(machine.on(RESTART), (no("games"), vec![]));
    deployed(&machine, "1");
    for (name, value) in [
        ("kept", json!(1)),
        ("bridged", json!(1)),
        ("engine_revisions", json!(["d".repeat(40)])),
    ] {
        machine.state["games"] = kept.clone();
        machine.state["games"][name] = value;
        assert_eq!(machine.on(RESTART), (no("games"), vec![]), "{name}");
    }
}

#[test]
fn a_deploy_a_backup_and_a_foreign_hold_come_first() {
    let machine = Machine::new();
    for name in ["opt/lock", "opt/backup.lock"] {
        std::fs::write(machine.at(name), "").unwrap();
        let lock = std::fs::File::open(machine.at(name)).unwrap();
        lock.try_lock().unwrap();
        for order in [RESTART, AGENT, BACKUP] {
            assert_eq!(machine.on(order), (no("busy"), vec![]), "{name} {order}");
        }
        assert!(!machine.held());
        lock.unlock().unwrap();
    }
    std::fs::write(machine.at("run/admission-hold"), "somebody's\n").unwrap();
    assert_eq!(machine.on(RESTART), (no("games"), vec![]));
    assert_eq!(
        std::fs::read_to_string(machine.at("run/admission-hold")).unwrap(),
        "somebody's\n"
    );
    // One without a hold at all cannot be kept from beginning a game.
    std::fs::write(machine.at("etc/gateway.env"), "").unwrap();
    assert_eq!(machine.on(RESTART), (no("operator"), vec![]));
}

#[test]
fn a_backup_is_the_other_service_s() {
    let machine = Machine::new();
    assert_eq!(
        machine.on(BACKUP),
        (
            yes(),
            vec![
                "systemctl cat baylee-backup.service".into(),
                "systemctl start --no-block baylee-backup.service".into(),
            ]
        )
    );
}

#[test]
fn whoever_writes_one_after_the_other_gets_so_many_an_hour() {
    let machine = Machine::new();
    let done = (0..20).filter(|_| machine.on(RESTART).0 == yes()).count();
    assert_eq!(done, 6);
    assert_eq!(
        machine.on(AGENT),
        (no("often"), vec![]),
        "counted with the others"
    );
    let done = (0..10).filter(|_| machine.on(BACKUP).0 == yes()).count();
    assert_eq!(done, 3);
    // An hour later.
    let counted = std::fs::read_to_string(machine.at("state/count.json")).unwrap();
    let mut counted: Value = serde_json::from_str(&counted).unwrap();
    for times in counted.as_object_mut().unwrap().values_mut() {
        for at in times.as_array_mut().unwrap() {
            *at = json!(at.as_u64().unwrap() - 3600);
        }
    }
    std::fs::write(machine.at("state/count.json"), counted.to_string()).unwrap();
    assert_eq!(machine.on(RESTART).0, yes());
    // What cannot be counted is not done.
    std::fs::remove_dir_all(machine.at("state")).unwrap();
    assert_eq!(machine.on(RESTART), (no("disk"), vec![]));
}

#[test]
fn nothing_but_a_small_file_of_the_gateway_s_user_is_an_order() {
    let machine = Machine::new();
    let order = machine.at("run/in/order.json");
    let dropped = (Value::Null, vec![]);

    let own = std::fs::metadata(machine.at("run/in")).unwrap().uid();
    machine.put(RESTART);
    let mut foreign = machine.command();
    foreign.env("BAYLEE_ORDERS_FROM_UID", (own + 1).to_string());
    assert_eq!(machine.runs_as(foreign), dropped, "another user's");

    assert_eq!(machine.on("{\"id\":\"1\",\"what\":\"ba"), dropped);
    assert_eq!(
        machine.on(&format!("{RESTART}{}", " ".repeat(2000))),
        dropped,
        "too large"
    );
    std::fs::write(machine.at("elsewhere"), RESTART).unwrap();
    symlink(machine.at("elsewhere"), &order).unwrap();
    assert_eq!(machine.runs(), dropped, "a link");
    assert!(machine.at("elsewhere").exists());
    std::fs::create_dir(&order).unwrap();
    std::fs::write(order.join("x"), "").unwrap();
    assert_eq!(machine.runs(), dropped, "a directory");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&order)
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(machine.runs(), dropped, "a pipe nobody writes to");
    assert_eq!(machine.runs(), dropped, "nothing");
    // An order for somebody else has its answer.
    assert_eq!(
        machine.on(r#"{"id":"1","what":"look"}"#),
        (no("unknown"), vec![])
    );
}

/// The directory of the answers is root's. A link there all the same is
/// replaced and not followed.
#[test]
fn an_answer_is_never_written_through_a_link() {
    let machine = Machine::new();
    let victim = machine.at("victim");
    std::fs::write(&victim, "as it was").unwrap();
    for name in ["answer.json", "answer.new"] {
        symlink(&victim, machine.at("run/out").join(name)).unwrap();
    }
    assert_eq!(machine.on(BACKUP).0, yes());
    assert_eq!(std::fs::read_to_string(&victim).unwrap(), "as it was");
}

#[test]
fn a_run_that_was_cut_off_leaves_admission_open_again() {
    let machine = Machine::new();
    let release = || {
        let mut command = machine.command();
        command.arg("--release");
        assert!(command.output().unwrap().status.success());
    };
    std::fs::write(
        machine.at("run/admission-hold"),
        "baylee-orders admission hold\n",
    )
    .unwrap();
    release();
    assert!(!machine.held());
    std::fs::write(
        machine.at("run/admission-hold"),
        "baylee-reboot admission hold\n",
    )
    .unwrap();
    release();
    assert!(machine.held(), "another's stays");
}
