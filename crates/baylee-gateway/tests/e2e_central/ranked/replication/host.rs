//! Real installed agent and per-match engine processes, each with a private gateway store.
use super::{Id, Registered, common};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tokio::runtime::Runtime;
use uuid::Uuid;

/// A folder with `baylee-gateway`, `baylee-agent` and `baylee-engine-server`
/// of another clean build (`cargo dev central integration --next`). With it a
/// host comes back updated to that build and keeps this build's engine for the
/// matches that began on it.
const NEXT: &str = "BAYLEE_E2E_NEXT";

pub(in super::super) struct Host {
    agent: Option<Agent>,
    pub(in super::super) registered: Registered,
}

/// The program `name` this test was built with.
fn own(name: &str) -> PathBuf {
    Path::new(env!("CARGO_BIN_EXE_baylee-gateway"))
        .with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// `host_id`'s advertised build, while it offers one.
fn offered(rt: &Runtime, db: &DatabaseConnection, host: &Registered) -> Option<Vec<u8>> {
    let query = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT compatibility FROM central_identity.ranked_hosts WHERE host_id=$1",
        [Uuid::from_bytes(host.id).into()],
    );
    rt.block_on(db.query_one_raw(query))
        .unwrap()?
        .try_get("", "compatibility")
        .unwrap()
}

impl Host {
    pub(in super::super) fn start(
        rt: &Runtime,
        db: &DatabaseConnection,
        registered: Registered,
    ) -> Self {
        rt.block_on(common::ranked::seed(&registered.gateway));
        let mut agent = Agent::start(&registered, own, None);
        let id = Uuid::from_bytes(registered.id);
        let until = Instant::now() + Duration::from_secs(65);
        loop {
            assert!(
                agent.0.try_wait().unwrap().is_none(),
                "agent terminated before advertising"
            );
            let query = Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT EXISTS (SELECT 1 FROM central_identity.ranked_hosts WHERE host_id=$1
                 AND capacity>0 AND octet_length(compatibility)=32) AS ready",
                [id.into()],
            );
            let row = rt.block_on(db.query_one_raw(query)).unwrap().unwrap();
            if row.try_get::<bool>("", "ready").unwrap() {
                break;
            }
            assert!(
                Instant::now() < until,
                "verified agent never advertised a clean compatible build"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        Self {
            agent: Some(agent),
            registered,
        }
    }

    /// Stops the gateway as an update does and starts it again at its address:
    /// with another build's programs where the run was given some ([`NEXT`]),
    /// else with the same, and then its agent stays and dials again.
    ///
    /// An updated host has to offer its new build while it still plays on the
    /// old one, whose engine its agent keeps.
    pub(in super::super) fn comes_back(&mut self, rt: &Runtime, db: &DatabaseConnection) {
        let next = std::env::var_os(NEXT).map(PathBuf::from);
        let before = offered(rt, db, &self.registered);
        assert!(before.is_some(), "the host offered no build");
        let next = next.map(|folder| {
            move |name: &str| folder.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
        });
        let gateway = &mut self.registered.gateway;
        let port = gateway.port;
        assert!(gateway.stop());
        gateway.env.push(("PORT".into(), port.to_string()));
        if let Some(next) = &next {
            self.agent = None;
            gateway.program = next("baylee-gateway");
        }
        gateway.restart();
        assert_eq!(gateway.port, port);
        common::central_ready(port);
        let Some(next) = next else { return };
        self.agent = Some(Agent::start(
            &self.registered,
            next,
            Some(own("baylee-engine-server")),
        ));
        let until = Instant::now() + Duration::from_secs(65);
        while offered(rt, db, &self.registered).is_none_or(|now| Some(now) == before) {
            assert!(
                Instant::now() < until,
                "the updated host never offered its new build"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// Takes away what this host's engine was given when `match_id` began, as
    /// if an older gateway had not stored it.
    pub(super) fn forgets_opening(&self, match_id: Id) -> String {
        let gateway = &self.registered.gateway;
        let id = Uuid::from_bytes(match_id);
        let opening = self.opening(match_id);
        assert!(!opening.is_empty(), "the host stored the opening");
        gateway.sql(&format!(
            "UPDATE ranked_run SET opening=NULL WHERE match_id='{id}'"
        ));
        opening
    }

    pub(super) fn opening(&self, match_id: Id) -> String {
        let id = Uuid::from_bytes(match_id);
        self.registered.gateway.text(&format!(
            "SELECT coalesce((SELECT encode(opening,'hex') FROM ranked_run WHERE match_id='{id}'),'')"
        ))
    }

    pub(super) fn is_given_opening(&self, match_id: Id, opening: &str) {
        let id = Uuid::from_bytes(match_id);
        self.registered.gateway.sql(&format!(
            "UPDATE ranked_run SET opening=decode('{opening}','hex') WHERE match_id='{id}'"
        ));
    }

    /// Whether the host offers the build the mirrored match is played on.
    /// Central writes none down for a match on one host.
    pub(super) fn offers_build_of(
        &self,
        rt: &Runtime,
        db: &DatabaseConnection,
        match_id: Id,
    ) -> bool {
        let query = Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT compatibility FROM central_identity.ranked_replicas WHERE match_id=$1",
            [Uuid::from_bytes(match_id).into()],
        );
        let row = rt.block_on(db.query_one_raw(query)).unwrap().unwrap();
        let played: Option<Vec<u8>> = row.try_get("", "compatibility").unwrap();
        assert!(played.is_some(), "a pair is given one build");
        offered(rt, db, &self.registered) == played
    }

    /// Whether [`Self::comes_back`] brings another build.
    pub(super) fn updates() -> bool {
        std::env::var_os(NEXT).is_some()
    }

    /// Starts the gateway again where it was.
    #[cfg(feature = "test-packages")]
    pub(super) fn restarts_gateway(&mut self) {
        let gateway = &mut self.registered.gateway;
        let port = gateway.port;
        gateway.env.push(("PORT".into(), port.to_string()));
        gateway.restart();
        assert_eq!(gateway.port, port);
        common::central_ready(port);
    }

    /// A host of another release: `registered`'s gateway runs it already.
    #[cfg(feature = "test-packages")]
    pub(super) fn of_release(registered: Registered, folder: &Path) -> Self {
        let folder = folder.to_owned();
        // A package's ranked engine is the one with the loop rules.
        let program = move |name: &str| {
            let ranked = name == "baylee-engine-server";
            folder.join(if ranked {
                "baylee-engine-standard-loops"
            } else {
                name
            })
        };
        let agent = Agent::start(&registered, program, None);
        Self {
            agent: Some(agent),
            registered,
        }
    }

    /// Its gateway's process, to cut it off.
    #[cfg(feature = "test-packages")]
    pub(super) fn gateway_pid(&self) -> u32 {
        self.registered.gateway.pid()
    }

    /// The engines its agent runs now.
    #[cfg(feature = "test-packages")]
    pub(super) fn engines(&self) -> Vec<u32> {
        let agent = self.agent.as_ref().expect("a host has its agent").0.id();
        let tasks = std::fs::read_dir(format!("/proc/{agent}/task")).unwrap();
        tasks
            .filter_map(|task| {
                std::fs::read_to_string(task.ok()?.path().join("children")).ok()
            })
            .flat_map(|children| {
                children
                    .split_whitespace()
                    .map(|pid| pid.parse().unwrap())
                    .collect::<Vec<u32>>()
            })
            .collect()
    }

    pub(super) fn crash_gateway(&mut self) {
        let agent = self.agent.as_mut().expect("a host has its agent");
        assert!(agent.0.try_wait().unwrap().is_none());
        self.registered.gateway.crash();
    }
}

struct Agent(Child);

impl Agent {
    /// `program`'s agent with its engine, and `older`'s for the matches that
    /// began before an update.
    fn start(host: &Registered, program: impl Fn(&str) -> PathBuf, older: Option<PathBuf>) -> Self {
        let mut cmd = Command::new(program("baylee-agent"));
        cmd.env_clear()
            .env("BAYLEE_GATEWAY", &host.origin)
            .env("BAYLEE_AGENT_TOKEN", &host.gateway.agent_token)
            .env("BAYLEE_AGENT_NAME", "replication-e2e-agent")
            .env("BAYLEE_AGENT_CAPACITY", "1")
            .env("BAYLEE_ENGINE_BIN", program("baylee-engine-server"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(older) = older {
            cmd.env("BAYLEE_ENGINE_BINS", older);
        }
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
        Self(cmd.spawn().expect("start the compiled production agent"))
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(Some(_))) {
            return;
        }
        #[cfg(unix)]
        {
            let pid = self.0.id().to_string();
            let _ = Command::new("/bin/kill").args(["-TERM", &pid]).status();
            let until = Instant::now() + Duration::from_secs(5);
            while Instant::now() < until {
                if matches!(self.0.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            // The group leader has not yet been reaped. It and all engines in
            // its private process group belong exclusively to this test.
            let _ = Command::new("/bin/kill")
                .args(["-KILL", "--", &format!("-{pid}")])
                .status();
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
