//! One scenario's world: its folder, database, release page and gateway.

use crate::common::{self, Socket, http, json_field};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use baylee_companions::testkit::{Answer, Release, Server};
use baylee_engine::choice::{Pending, timeout_answer};
use baylee_protocol::v1::{self, Envelope};
use sea_orm::ConnectionTrait as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const T1: &str = "0.5.5-t1";
pub const T2: &str = "0.5.5-t2";
/// `cargo dev`'s fixture image (`fixture.rs`), present wherever it ran.
const IMAGE: &str = "ghcr.io/acevik/postgres@sha256:77f585114c32fbca283dc835b0596f4e52b51b4c6662d7810b2f4084f60a1873";

const ADMIN: &str = "joint-admin-token-of-this-machine";

const OLD_PROGRAMS: [&str; 4] = [
    "baylee-gateway",
    "baylee-agent",
    "baylee-engine-server",
    "baylee-engine-standard-loops",
];

/// The folder `cargo dev joint` built into.
pub fn work() -> PathBuf {
    std::env::var_os("BAYLEE_JOINT")
        .expect("run these with `cargo dev joint`")
        .into()
}

pub fn built(version: &str) -> PathBuf {
    work().join("p").join(version)
}

fn commit(version: &str) -> String {
    std::fs::read_to_string(built(version).join("commit")).expect("the build's commit")
}

fn random() -> [u8; 32] {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("OS randomness");
    bytes
}

pub fn expected(what: &str) {
    println!("EXPECTED {what}");
}

pub fn saw(what: &str) {
    println!("SAW {what}");
}

async fn sql(url: &str, statement: &str) {
    let db = sea_orm::Database::connect(url).await.expect("the database");
    db.execute_unprepared(statement).await.expect("a statement");
    db.close().await.expect("closing");
}

pub struct World {
    pub name: String,
    pub dir: PathBuf,
    admin: String,
    pub database: String,
    pub server: Server,
    seed: String,
    pub port: u16,
    /// The administration's own listener.
    pub admin_port: u16,
    account: uuid::Uuid,
    pub token: String,
    child: Option<Child>,
    contained: bool,
}

impl World {
    pub async fn new(label: &str) -> Self {
        let admin = common::database_url();
        let r = random();
        let tag = format!("{:08x}", u32::from_le_bytes([r[0], r[1], r[2], r[3]]));
        let name = format!("{label}-{tag}");
        // Short: the parts' socket lies under it.
        let dir = work().join("r").join(&tag);
        for sub in ["bin", "home", "tmp", "state"] {
            std::fs::create_dir_all(dir.join(sub)).expect("a folder");
        }
        #[cfg(unix)]
        {
            std::fs::set_permissions(
                dir.join("state"),
                std::os::unix::fs::PermissionsExt::from_mode(0o700),
            )
            .expect("a private state folder");
        }
        let database = format!("joint_{tag}");
        sql(&admin, &format!("CREATE DATABASE {database}")).await;
        // Both held until both are chosen, so that they differ.
        let [port, admin_port] = [(); 2]
            .map(|()| std::net::TcpListener::bind("127.0.0.1:0").expect("a port"))
            .each_ref()
            .map(|held| held.local_addr().expect("an address").port());
        Self {
            name,
            dir,
            admin,
            database,
            server: Server::start(),
            seed: STANDARD.encode(random()),
            port,
            admin_port,
            account: uuid::Uuid::now_v7(),
            token: String::new(),
            child: None,
            contained: false,
        }
    }

    pub fn url(&self) -> String {
        let (base, _) = self.admin.rsplit_once('/').expect("a database in the URL");
        format!("{base}/{}", self.database)
    }

    pub fn pack(version: &str, programs: &Path, seed: &str) -> Release {
        let key = baylee_package::signing_key(seed).expect("a seed");
        Release::pack(version, &commit(version_built(version)), programs, &key)
    }

    /// `version`'s package as the pipeline makes it, signed with this run's key.
    pub fn release(&self, version: &str) -> Release {
        Self::pack(version, &built(version), &self.seed)
    }

    pub fn seed(&self) -> &str {
        &self.seed
    }

    pub fn publish(&self, release: &Release) {
        release.publish(&self.server);
    }

    /// What the releases page lists.
    pub fn list(&self, versions: &[&str]) {
        let list: Vec<_> = versions
            .iter()
            .flat_map(|version| {
                ["", "server/"].map(|kind| {
                    serde_json::json!({"tag_name": format!("{kind}v{version}"),
                        "prerelease": true,
                        "html_url": "https://github.com/AceVik/baylee", "assets": []})
                })
            })
            .collect();
        let body = serde_json::to_vec(&list).expect("json");
        self.server.put("/releases", Answer::Whole(body));
    }

    /// The administration page's choice, as it lies in the state folder.
    pub fn choose(&self, mode: &str) {
        std::fs::write(
            self.dir.join("state/updates.json"),
            format!("{{\"mode\":\"{mode}\",\"yes\":null}}\n"),
        )
        .expect("the choice");
    }

    fn public_key(&self) -> String {
        let key = baylee_package::signing_key(&self.seed).expect("a seed");
        STANDARD.encode(key.verifying_key().as_bytes())
    }

    /// Everything the gateway is told: a database, and what keeps the test on
    /// this machine.
    pub fn environment(&self) -> Vec<(&'static str, String)> {
        let under = |sub: &str| self.dir.join(sub).display().to_string();
        vec![
            ("PATH", std::env::var("PATH").unwrap_or_default()),
            ("HOME", under("home")),
            ("TMPDIR", under("tmp")),
            ("RUST_LOG", "info".into()),
            ("DATABASE_URL", self.url()),
            // The test's release page and key, in place of GitHub and ours.
            (
                "BAYLEE_TEST_PACKAGES",
                format!("{} {}", self.server.base, self.public_key()),
            ),
            ("BAYLEE_STATE_DIR", under("state")),
            ("BAYLEE_BIND", "127.0.0.1".into()),
            ("PORT", self.port.to_string()),
            // Who may play here, and nothing fetched from anybody else.
            ("BAYLEE_CATALOG_UPDATES", "off".into()),
            ("BAYLEE_BANLIST_UPDATES", "off".into()),
            ("BAYLEE_ART_PATH", "off".into()),
            ("BAYLEE_DECK_IMAGE_PATH", "off".into()),
            ("BAYLEE_TERMS_PATH", "off".into()),
            ("BAYLEE_LAB_ACCOUNTS", self.account.to_string()),
            ("BAYLEE_ADMIN_TOKEN", ADMIN.into()),
            // One console per world: they run side by side.
            (
                "BAYLEE_ADMIN_BIND",
                format!("127.0.0.1:{}", self.admin_port),
            ),
            ("NO_PROXY", "127.0.0.1,localhost".into()),
            ("HTTPS_PROXY", "http://127.0.0.1:9".into()),
        ]
    }

    pub fn log_path(&self) -> PathBuf {
        self.dir.join("gateway.log")
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.log_path()).unwrap_or_default()
    }

    /// The last line of the log that holds `what`.
    pub fn line(&self, what: &str) -> Option<String> {
        self.log()
            .lines()
            .rev()
            .find(|line| line.contains(what))
            .map(str::to_owned)
    }

    /// Starts the first version's gateway, alone in its folder.
    pub fn start(&mut self) {
        self.start_with(&[]);
    }

    pub fn start_with(&mut self, more: &[(&str, &str)]) {
        let program = self.dir.join("bin/baylee-gateway");
        if !program.exists() {
            std::fs::copy(built(T1).join("baylee-gateway"), &program).expect("the gateway");
        }
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path())
            .expect("the log");
        let child = Command::new(program)
            .env_clear()
            .envs(self.environment())
            .envs(more.iter().copied())
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .stdout(log.try_clone().expect("the log"))
            .stderr(log)
            .spawn()
            .expect("the gateway starts");
        self.child = Some(child);
    }

    /// The programs of the release before, run as its operator ran them: the
    /// gateway with a token, and an agent of their own beside it.
    pub fn start_old(&mut self) -> Child {
        let old = self.dir.join("old");
        std::fs::create_dir_all(&old).expect("a folder");
        for name in OLD_PROGRAMS {
            std::fs::copy(built("old").join(name), old.join(name)).expect("an old program");
        }
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path())
            .expect("the log");
        let spawn = |program: &str, more: &[(&str, String)]| {
            Command::new(old.join(program))
                .env_clear()
                .envs(self.environment())
                .envs(more.iter().cloned())
                .current_dir(&self.dir)
                .stdin(Stdio::null())
                .stdout(log.try_clone().expect("the log"))
                .stderr(log.try_clone().expect("the log"))
                .spawn()
                .expect("an old program starts")
        };
        let token = ("BAYLEE_AGENT_TOKEN", "joint-agent".to_owned());
        let gateway = spawn(
            "baylee-gateway",
            &[
                token.clone(),
                ("BAYLEE_AUTH_MODE", "mixed".to_owned()),
                ("STORE_PATH", self.dir.join("store").display().to_string()),
            ],
        );
        let engine = |name: &str| old.join(name).display().to_string();
        let agent = spawn(
            "baylee-agent",
            &[
                token,
                ("BAYLEE_GATEWAY", format!("http://127.0.0.1:{}", self.port)),
                ("BAYLEE_ENGINE_BIN", engine("baylee-engine-server")),
                ("BAYLEE_ENGINE_BINS", engine("baylee-engine-standard-loops")),
            ],
        );
        self.child = Some(gateway);
        agent
    }

    /// Stops the old gateway, then its agent, as a machine going down does,
    /// and leaves its agent and engines where the new gateway will lie.
    pub async fn stop_old(&mut self, mut agent: Child) {
        let mut gateway = self.child.take().expect("started");
        signal("-TERM", gateway.id());
        self.wait("end of the old gateway", 60, || {
            gateway.try_wait().expect("the gateway").map(drop)
        })
        .await;
        signal("-TERM", agent.id());
        self.wait("end of the old agent", 60, || {
            agent.try_wait().expect("the agent").map(drop)
        })
        .await;
        self.all_gone().await;
        for name in &OLD_PROGRAMS[1..] {
            std::fs::copy(
                self.dir.join("old").join(name),
                self.dir.join("bin").join(name),
            )
            .expect("an old program");
        }
    }

    /// The same gateway as root in a container, its state in `state`. The
    /// image is the fixture's PostgreSQL one (it is there already) with this
    /// machine's programs and libraries laid over it.
    pub fn start_in_container(&mut self, state: &str, more: &[&str]) {
        let program = self.dir.join("bin/baylee-gateway");
        if !program.exists() {
            std::fs::copy(built(T1).join("baylee-gateway"), &program).expect("the gateway");
        }
        // Root refuses a state folder under one that others may write.
        std::fs::set_permissions(
            &self.dir,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("the folder");
        let dir = self.dir.display().to_string();
        let name = self.container();
        let mut run = Command::new("docker");
        run.args(["run", "--detach", "--init", "--name", &name])
            .args(["--network", "host", "--user", "0"])
            .args(["--volume", "/usr:/usr:ro", "--volume", "/lib:/lib:ro"])
            .args(["--volume", "/lib64:/lib64:ro"])
            .args(["--volume", &format!("{dir}:{dir}"), "--workdir", &dir])
            .args(more);
        for (key, value) in self.environment() {
            let value = if key == "BAYLEE_STATE_DIR" {
                self.dir.join(state).display().to_string()
            } else {
                value
            };
            // Named only: the value stays out of the process list.
            run.args(["--env", key]).env(key, value);
        }
        // `PATH` named that way would also change where `docker` is found.
        run.arg("--entrypoint").arg(&program).arg(IMAGE);
        let out = run.output().expect("docker");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        self.contained = true;
        self.follow();
    }

    fn container(&self) -> String {
        format!("baylee-joint-{}", self.database)
    }

    /// The container's output into the scenario's log, until it ends.
    fn follow(&self) {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path())
            .expect("the log");
        let mut follow = Command::new("docker")
            .args(["logs", "--follow", "--since", "1s", &self.container()])
            .stdout(log.try_clone().expect("the log"))
            .stderr(log)
            .spawn()
            .expect("docker logs");
        std::thread::spawn(move || follow.wait());
    }

    fn docker(args: &[&str]) {
        let out = Command::new("docker").args(args).output().expect("docker");
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    pub fn restart_container(&self) {
        Self::docker(&["restart", "--time", "60", &self.container()]);
        self.follow();
    }

    pub fn stop_container(&mut self) {
        Self::docker(&["stop", "--time", "60", &self.container()]);
        Self::docker(&["rm", &self.container()]);
        self.contained = false;
    }

    /// Gives what root wrote back to whoever runs the test.
    pub fn hand_back(&self) {
        use std::os::unix::fs::MetadataExt as _;
        let owner = std::fs::metadata(&self.dir).expect("the folder");
        let owner = format!("{}:{}", owner.uid(), owner.gid());
        let mount = format!("{}:/given", self.dir.display());
        Self::docker(&[
            "run",
            "--rm",
            "--volume",
            &mount,
            "--entrypoint",
            "chown",
            IMAGE,
            "-R",
            &owner,
            "/given",
        ]);
    }

    /// Processes whose program lies in this world's folder: id and program.
    pub fn processes(&self) -> Vec<(u32, PathBuf)> {
        std::fs::read_dir("/proc")
            .expect("/proc")
            .flatten()
            .filter_map(|entry| {
                let id = entry.file_name().to_string_lossy().parse().ok()?;
                let program = std::fs::read_link(entry.path().join("exe")).ok()?;
                program.starts_with(&self.dir).then_some((id, program))
            })
            .collect()
    }

    /// The engines running, by the package folder their program lies in.
    pub fn engines(&self) -> Vec<String> {
        let store = self.dir.join("state/packages");
        self.processes()
            .iter()
            .filter(|(_, program)| {
                program
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("baylee-engine-"))
            })
            .filter_map(|(_, program)| {
                let under = program.strip_prefix(&store).ok()?;
                Some(
                    under
                        .components()
                        .next()?
                        .as_os_str()
                        .to_string_lossy()
                        .into_owned(),
                )
            })
            .collect()
    }

    /// Waits for `check`, or fails with the end of the log.
    pub async fn wait<T>(
        &self,
        what: &str,
        within: u64,
        mut check: impl FnMut() -> Option<T>,
    ) -> T {
        let until = Instant::now() + Duration::from_secs(within);
        loop {
            if let Some(found) = check() {
                return found;
            }
            if Instant::now() > until {
                let log = self.log();
                let lines: Vec<&str> = log.lines().collect();
                panic!(
                    "{}: no {what} within {within} s; processes {:?}; the log ends:\n{}",
                    self.name,
                    self.processes(),
                    lines[lines.len().saturating_sub(40)..].join("\n")
                );
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    fn health(&self) -> Option<serde_json::Value> {
        std::net::TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        // The gateway may go between the two connections of a switch.
        let port = self.port;
        let (status, body) =
            std::panic::catch_unwind(move || http(port, "GET", "/health", None, "")).ok()?;
        (status == 200).then(|| serde_json::from_str(&body).ok())?
    }

    /// The version of the gateway that serves with an agent connected.
    pub fn serving(&self) -> Option<String> {
        let health = self.health()?;
        (health["agents"]["connected"] == 1).then(|| {
            health["version"]
                .as_str()
                // "<version>+build.<n> (<commit>)".
                .and_then(|said| said.split('+').next())
                .map(str::to_owned)
        })?
    }

    pub async fn up(&self, version: &str, within: u64) {
        self.wait(&format!("gateway {version} with an agent"), within, || {
            self.serving().filter(|v| v == version)
        })
        .await;
    }

    /// An account the gateway knows, made once its database is there.
    pub async fn sign_in(&mut self) {
        let (token, insert) = common::session_sql(self.account, "joint", "Joint");
        sql(&self.url(), &insert).await;
        // A lab table checks its decks as ranked does, against the card table.
        common::ranked::seed_at(&self.url()).await;
        self.token = token;
    }

    /// Opens a casual table against the house and keeps the hand.
    pub async fn a_table(&self) -> Table {
        let (status, body) = http(
            self.port,
            "POST",
            "/decks",
            Some(&self.token),
            "{\"name\":\"d\",\"cards\":[\"60 Swamp\"]}",
        );
        assert_eq!(status, 200, "{body}");
        let deck = json_field(&body, "deck_id");
        let create = format!("{{\"deck_id\":\"{deck}\",\"mode\":\"ai\"}}");
        let (status, body) = http(
            self.port,
            "POST",
            "/lobby/games",
            Some(&self.token),
            &create,
        );
        assert_eq!(status, 200, "{body}");
        let game = json_field(&body, "game_id").to_owned();
        let seat = json_field(&body, "seat_token").to_owned();
        let mut socket = common::dial_seat(self.port, &game, &seat).await;
        let question = asked(&mut socket).await;
        Table {
            game,
            seat,
            socket,
            question,
            answered: 0,
        }
    }

    /// The operator's own program.
    pub fn pid(&self) -> u32 {
        self.child.as_ref().expect("started").id()
    }

    /// The parent of a process.
    pub fn parent(id: u32) -> u32 {
        std::fs::read_to_string(format!("/proc/{id}/stat"))
            .ok()
            .and_then(|stat| {
                let (_, rest) = stat.rsplit_once(") ")?;
                rest.split(' ').nth(1)?.parse().ok()
            })
            .unwrap_or_default()
    }

    /// The gateway programs of `version`'s package: the release's supervisor,
    /// a child of the operator's program, and the gateway that serves.
    pub fn release_of(&self, version: &str) -> (Option<u32>, Option<u32>) {
        let package = self.dir.join(format!("state/packages/{version}-"));
        let package = package.to_string_lossy().into_owned();
        // Not the run that asks a package's gateway for its schema.
        let served = |id: u32| {
            std::fs::read(format!("/proc/{id}/cmdline"))
                .is_ok_and(|line| line.iter().filter(|byte| **byte == 0).count() == 1)
        };
        let all: Vec<u32> = self
            .processes()
            .iter()
            .filter(|(id, program)| {
                program.to_string_lossy().starts_with(&package)
                    && program.ends_with("baylee-gateway")
                    && served(*id)
            })
            .map(|(id, _)| *id)
            .collect();
        let above = |id: u32| Self::parent(id) == self.pid();
        (
            all.iter().copied().find(|id| above(*id)),
            all.iter().copied().find(|id| !above(*id)),
        )
    }

    /// SIGKILL to every process of this world at once, as a machine that
    /// loses power.
    pub async fn power_off(&mut self) {
        let ids: Vec<String> = self
            .processes()
            .iter()
            .map(|(id, _)| id.to_string())
            .collect();
        let _ = Command::new("kill")
            .arg("-KILL")
            .args(&ids)
            .stderr(Stdio::null())
            .status();
        if let Some(mut child) = self.child.take() {
            let _ = child.wait();
        }
        self.all_gone().await;
    }

    /// The administration's figures, the parts' rows among them.
    pub fn admin_stats(&self) -> String {
        let (status, body) = http(self.admin_port, "GET", "/admin/stats", Some(ADMIN), "");
        assert_eq!(status, 200, "{body}");
        let stats: serde_json::Value = serde_json::from_str(&body).expect("json");
        stats["parts"].to_string()
    }

    /// Opens a lab table whose one chair a seat bridge takes, and starts it:
    /// a game a restart would end. The start's status and words, and the
    /// bridge's socket, which holds the game.
    pub async fn a_bridged_table(&self) -> (u16, String, Option<Socket>) {
        let deck = serde_json::json!({"name": "Forests", "cards": ["60 Forest"]});
        let body = serde_json::json!({"format": "standard", "tag": "joint", "seats": [
            {"pilot": "chair", "deck": deck},
            {"pilot": "house", "level": "steady", "deck": deck}]});
        let host = Some(self.token.as_str());
        let (status, answer) = http(self.port, "POST", "/lab/tables", host, &body.to_string());
        assert_eq!(status, 200, "{answer}");
        let opened: serde_json::Value = serde_json::from_str(&answer).expect("json");
        let id = opened["game_id"].as_str().expect("an id").to_owned();
        let seat = opened["chairs"][0].as_u64().expect("a chair");
        let chair = format!("/lobby/games/{id}/chairs/{seat}");
        let (status, answer) = http(self.port, "POST", &format!("{chair}/ticket"), host, "{}");
        assert_eq!(status, 200, "{answer}");
        let ticket = json_field(&answer, "ticket").to_owned();
        let redeem = serde_json::json!({"display_name": "bridge",
            "deck": {"name": "swamps", "cards": ["60 Swamp"]}});
        let (status, answer) = http(
            self.port,
            "POST",
            &format!("{chair}/redeem"),
            Some(&ticket),
            &redeem.to_string(),
        );
        assert_eq!(status, 200, "{answer}");
        let seat_token = json_field(&answer, "seat_token").to_owned();
        let (status, answer) = http(
            self.port,
            "POST",
            &format!("/lobby/games/{id}/chair/ready"),
            Some(&seat_token),
            "{}",
        );
        assert_eq!(status, 204, "{answer}");
        let (status, answer) = http(
            self.port,
            "POST",
            &format!("/lobby/games/{id}/start"),
            host,
            "",
        );
        if status != 200 {
            return (status, answer, None);
        }
        let mut socket = common::dial_seat(self.port, &id, &seat_token).await;
        asked(&mut socket).await;
        (status, answer, Some(socket))
    }

    /// Stops the gateway as systemd does and expects every process gone.
    pub async fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            signal("-TERM", child.id());
            self.wait("end of the gateway", 60, || {
                child.try_wait().expect("the gateway").map(drop)
            })
            .await;
        }
        self.all_gone().await;
    }

    pub fn kill(&mut self) {
        let mut child = self.child.take().expect("started");
        child.kill().expect("killing");
        child.wait().expect("the gateway");
    }

    pub async fn all_gone(&self) {
        self.wait("end of every process", 30, || {
            self.processes().is_empty().then_some(())
        })
        .await;
    }

    /// Ends the scenario: nothing runs, no database and no folder stays.
    pub async fn leave(mut self) {
        self.stop().await;
        sql(
            &self.admin,
            &format!("DROP DATABASE {} WITH (FORCE)", self.database),
        )
        .await;
        std::fs::remove_dir_all(&self.dir).expect("removing the folder");
        saw(&format!(
            "{}: no process, database or folder left",
            self.name
        ));
    }
}

/// After a scenario that failed: the processes go, the folder and its log stay.
impl Drop for World {
    fn drop(&mut self) {
        if self.contained {
            let _ = Command::new("docker")
                .args(["rm", "--force", &self.container()])
                .output();
            // Root's files, which nobody else could remove.
            if self.dir.exists() {
                self.hand_back();
            }
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if self.dir.exists() {
            for (id, _) in self.processes() {
                signal("-KILL", id);
            }
            println!(
                "{}: its folder is kept at {}",
                self.name,
                self.dir.display()
            );
        }
    }
}

/// The build a version's manifest names: a version nobody built is packed
/// from the first.
fn version_built(version: &str) -> &str {
    if version == T2 { T2 } else { T1 }
}

pub fn signal(name: &str, id: u32) {
    let _ = Command::new("kill")
        .args([name, &id.to_string()])
        .stderr(Stdio::null())
        .status();
}

/// A casual table with one person's seat, at a question.
pub struct Table {
    pub game: String,
    pub seat: String,
    socket: Socket,
    pub question: Vec<u8>,
    pub answered: usize,
}

impl Table {
    /// Answers what is asked, plainly, and waits for the next question.
    pub async fn answer(&mut self, times: usize) {
        for _ in 0..times {
            self.send_answer().await;
            self.question = asked(&mut self.socket).await;
        }
    }

    async fn send_answer(&mut self) {
        let pending: Pending = baylee_core::wire::decode(&self.question).expect("a question");
        let action = timeout_answer(&pending).expect("a plain answer");
        common::send(
            &mut self.socket,
            &Envelope {
                msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
                    game_id: String::new(),
                    seat_token: String::new(),
                    action: baylee_core::wire::encode(&action),
                })),
            },
        )
        .await;
        self.answered += 1;
    }

    /// Sits down again after the gateway was replaced: the question must be
    /// the one that was open.
    pub async fn again(&mut self, port: u16) {
        self.socket = common::dial_seat(port, &self.game, &self.seat).await;
        let now = asked(&mut self.socket).await;
        assert!(
            now == self.question,
            "another question after {} answers: {:?} where {:?} was open",
            self.answered,
            baylee_core::wire::decode::<Pending>(&now),
            baylee_core::wire::decode::<Pending>(&self.question),
        );
        saw(&format!(
            "the table sits at the same question, {} answers in",
            self.answered
        ));
    }
}

/// The last question a seat is sent until it has been quiet for a moment.
async fn asked(socket: &mut Socket) -> Vec<u8> {
    let mut last = None;
    loop {
        let quiet = Duration::from_millis(if last.is_some() { 700 } else { 60_000 });
        match tokio::time::timeout(quiet, common::next_msg(socket)).await {
            Ok(Some(v1::envelope::Msg::GameStatic(_))) => {
                common::send(
                    socket,
                    &Envelope {
                        msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
                    },
                )
                .await;
            }
            Ok(Some(v1::envelope::Msg::ChoiceRequest(c))) => last = Some(c.pending),
            Ok(Some(_)) => {}
            Ok(None) => panic!("the seat's socket closed before a question"),
            Err(_) => return last.expect("the seat is asked within a minute"),
        }
    }
}
