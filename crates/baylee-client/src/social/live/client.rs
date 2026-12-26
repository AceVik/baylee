//! The director's side: a client in a process of its own, and the servers'
//! side of the run ([`Servers`]).
use super::peer::ANSWER;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// How long a step may take on a machine that builds beside it.
pub(super) const PATIENCE: Duration = Duration::from_secs(40);

/// The real servers of the run (`cargo dev central chat`).
pub(super) struct Servers {
    ready: PathBuf,
    pub(super) central: String,
    pub(super) gateway: String,
}

impl Servers {
    pub(super) fn stand() -> Self {
        let ready = PathBuf::from(
            std::env::var_os("BAYLEE_CHAT_SERVERS_READY")
                .expect("run with `cargo dev central chat`"),
        );
        let told: Value = serde_json::from_slice(&std::fs::read(&ready).unwrap()).unwrap();
        assert_eq!(told["mode"], "synthetic-only");
        let origin = |key: &str| {
            let origin = told[key].as_str().unwrap().to_owned();
            assert!(origin.starts_with("http://127.0.0.1:"), "{origin}");
            origin
        };
        Self {
            central: origin("central"),
            gateway: origin("gateway"),
            ready,
        }
    }

    /// Asks the side that owns the servers' databases.
    pub(super) fn ask(&self, asked: &Value) -> Value {
        let answer = self.ready.with_extension("answer");
        let _ = std::fs::remove_file(&answer);
        let part = self.ready.with_extension("asking");
        std::fs::write(&part, asked.to_string()).unwrap();
        std::fs::rename(part, self.ready.with_extension("ask")).unwrap();
        let deadline = Instant::now() + PATIENCE;
        loop {
            if let Ok(bytes) = std::fs::read(&answer) {
                return serde_json::from_slice(&bytes).unwrap();
            }
            assert!(
                Instant::now() < deadline && !self.ready.with_extension("stop").exists(),
                "the servers do not answer {asked}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Runs `sql` at Baylee Central, for a past the clients cannot make.
    pub(super) fn central(&self, sql: &str) {
        self.ask(&json!({ "do": "central", "sql": sql }));
    }

    /// Runs `sql` at the gateway, for a past the clients cannot make.
    pub(super) fn gateway_sql(&self, sql: &str) {
        self.ask(&json!({ "do": "gateway", "sql": sql }));
    }

    /// How many chat devices the gateway lists for the account `tag`.
    pub(super) fn devices_at_gateway(&self, tag: &str) -> i64 {
        let tag = u32::from_str_radix(tag, 16).unwrap();
        self.ask(&json!({
            "do": "gateway_count",
            "sql": format!(
                "SELECT count(*) FROM social_device d \
                 JOIN account a ON a.id = d.account_id WHERE a.tag = {tag}"
            ),
        }))["count"]
            .as_i64()
            .unwrap()
    }

    /// A device of `player` from long ago: signed as it was, and nobody has
    /// its keys any more.
    pub(super) fn old_device(&self, player: &Player, seed: u64) {
        let (_, public) = baylee_seal::testkit::registered(&player.tag, seed);
        let hex = baylee_client_core::social::sealing::hex;
        let tag = u32::from_str_radix(&player.tag, 16).unwrap();
        self.gateway_sql(&format!(
            "INSERT INTO social_device (id, account_id, ik, dk, dsig, label, added_at) \
             SELECT '{}', id, decode('{}', 'hex'), decode('{}', 'hex'), decode('{}', 'hex'), \
             'macOS', now() - interval '60 days' FROM account WHERE tag = {tag}",
            public.id,
            hex(&public.ik),
            hex(&public.dk),
            hex(&public.dsig),
        ));
    }

    /// Makes two accounts friends at Baylee Central, one of whom may never
    /// have started a client.
    pub(super) fn befriend(&self, one: &Player, two: &Player) {
        let id = |player: &Player| {
            format!(
                "(SELECT id FROM central_identity.accounts WHERE tag = {})",
                u32::from_str_radix(&player.tag, 16).unwrap()
            )
        };
        let (one, two) = (id(one), id(two));
        self.central(&format!(
            "INSERT INTO central_identity.social_contacts (low, high, requested_by, accepted) \
             VALUES (LEAST({one}, {two}), GREATEST({one}, {two}), {one}, true)"
        ));
    }

    /// Gives the account a new vault, as a reset without the recovery code
    /// does: every session ends, and its next chat identity is another.
    pub(super) fn new_vault(&self, player: &Player) {
        self.ask(&json!({ "do": "new_vault", "username": player.username }));
    }

    /// How many messages Baylee Central has taken from the account `tag`.
    pub(super) fn stored_from(&self, tag: &str) -> i64 {
        let tag = u32::from_str_radix(tag, 16).unwrap();
        self.ask(&json!({
            "do": "central_count",
            "sql": format!(
                "SELECT count(*) FROM central_identity.chat_messages m \
                 JOIN central_identity.accounts a ON a.id = m.sender \
                 WHERE a.tag = {tag}"
            ),
        }))["count"]
            .as_i64()
            .unwrap()
    }
}

/// A synthetic account: registered once, signed in as often as a test likes.
#[derive(Clone)]
pub(super) struct Player {
    pub(super) username: String,
    pub(super) handle: String,
    pub(super) tag: String,
}

impl Player {
    /// A new account whose name begins with `name`.
    pub(super) fn register(servers: &Servers, name: &str) -> Self {
        Self::registered(servers, name, true)
    }

    /// One that never chose the name others see.
    pub(super) fn nameless(servers: &Servers, name: &str) -> Self {
        Self::registered(servers, name, false)
    }

    fn registered(servers: &Servers, name: &str, named: bool) -> Self {
        let id = uuid::Uuid::now_v7().simple().to_string();
        let username = format!("{name}_{}", &id[id.len() - 10..]);
        let told = servers.ask(&json!({
            "do": "register",
            "username": username,
            "display_name": named.then_some(name),
        }));
        let handle = told["handle"].as_str().unwrap().to_owned();
        let tag = handle.rsplit_once('#').unwrap().1.to_owned();
        Self {
            username,
            handle,
            tag,
        }
    }

    /// The conversation of these two.
    pub(super) fn with(&self, other: &Self) -> String {
        baylee_protocol::social::Conv::dm(&self.tag, &other.tag)
            .unwrap()
            .to_string()
    }
}

/// A machine somebody sits at: its config folder stays when its client goes.
pub(super) struct Machine {
    home: PathBuf,
}

impl Machine {
    pub(super) fn new() -> Self {
        let home = std::env::temp_dir().join(format!("baylee-chat-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&home).unwrap();
        Self { home }
    }

    /// Starts this build's client here.
    pub(super) fn start(&self) -> Client {
        self.start_program(&std::env::current_exe().unwrap(), &[])
    }

    /// Starts it with a clock that is `minutes` ahead (behind, below zero).
    pub(super) fn start_with_clock(&self, minutes: i64) -> Client {
        self.start_program(
            &std::env::current_exe().unwrap(),
            &[("BAYLEE_CHAT_PEER_CLOCK", (minutes * 60_000).to_string())],
        )
    }

    /// Starts `program`, a client's test program.
    pub(super) fn start_program(&self, program: &Path, env: &[(&str, String)]) -> Client {
        let mut child = Command::new(program)
            .args([
                "social::live::a_client_of_its_own",
                "--exact",
                "--ignored",
                "--nocapture",
            ])
            .env("BAYLEE_CHAT_PEER", "1")
            .env("XDG_CONFIG_HOME", self.home.join("config"))
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_DATA_HOME", self.home.join("data"))
            .env("HOME", &self.home)
            .envs(env.iter().map(|(key, value)| (*key, value.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let log = Arc::new(Mutex::new(String::new()));
        let kept = log.clone();
        let mut heard = child.stderr.take().unwrap();
        std::thread::spawn(move || {
            let mut bytes = [0_u8; 4096];
            while let Ok(read) = heard.read(&mut bytes)
                && read > 0
            {
                kept.lock()
                    .unwrap()
                    .push_str(&String::from_utf8_lossy(&bytes[..read]));
            }
        });
        let (send, answers) = mpsc::channel();
        let said = BufReader::new(child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for line in said.lines() {
                let Ok(line) = line else { break };
                if let Some(answer) = line.strip_prefix(ANSWER)
                    && send.send(serde_json::from_str(answer).unwrap()).is_err()
                {
                    break;
                }
            }
        });
        Client {
            orders: child.stdin.take(),
            child,
            answers,
            log,
        }
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// A running client.
pub(super) struct Client {
    child: Child,
    orders: Option<std::process::ChildStdin>,
    answers: mpsc::Receiver<Value>,
    log: Arc<Mutex<String>>,
}

impl Client {
    /// Gives an order and waits for its answer.
    pub(super) fn tell(&mut self, order: &Value) -> Value {
        let orders = self.orders.as_mut().expect("the client runs");
        writeln!(orders, "{order}").unwrap();
        orders.flush().unwrap();
        self.answers
            .recv_timeout(PATIENCE)
            .unwrap_or_else(|_| panic!("the client does not answer {order}\n{}", self.log()))
    }

    pub(super) fn state(&mut self) -> Value {
        self.tell(&json!({ "do": "state" }))
    }

    /// Everything the client logged.
    pub(super) fn log(&self) -> String {
        self.log.lock().unwrap().clone()
    }

    /// Waits until its state is as `wanted`.
    pub(super) fn until(&mut self, what: &str, wanted: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let state = self.state();
            if wanted(&state) {
                return state;
            }
            assert!(
                Instant::now() < deadline,
                "never came: {what}\nstate: {state:#}\nlog:\n{}",
                self.log()
            );
            std::thread::sleep(Duration::from_millis(60));
        }
    }

    /// Signs `player` in at Baylee Central, and on to the gateway if asked,
    /// and waits for the chat to stand.
    pub(super) fn sign_in(&mut self, servers: &Servers, player: &Player, gateway: bool) {
        self.log_in(servers, player, gateway);
        self.until("the chat stands", |s| {
            s["ready"] == true && (!gateway || s["at_gateway"] == true)
        });
    }

    /// Signs `player` in without waiting for the chat.
    pub(super) fn log_in(&mut self, servers: &Servers, player: &Player, gateway: bool) {
        let order = json!({
            "do": "sign_in",
            "central": servers.central,
            "gateway": gateway.then_some(&servers.gateway),
            "username": player.username,
        });
        // Central takes so many sign-ins a minute; a player waits as well.
        for _ in 0..4 {
            self.tell(&order);
            let deadline = Instant::now() + Duration::from_secs(20);
            while Instant::now() < deadline {
                if self.state()["signed_in"] == true {
                    return;
                }
                std::thread::sleep(Duration::from_millis(60));
            }
        }
        panic!("{} is not signed in\n{}", player.username, self.log());
    }

    /// Closes it as a player does.
    pub(super) fn quit(mut self) {
        self.tell(&json!({ "do": "quit" }));
        self.orders = None;
        let deadline = Instant::now() + PATIENCE;
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "the client does not close");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// A request of the player's at the gateway that must be served.
    pub(super) fn gateway(&mut self, method: &str, path: &str, body: &Value) -> Value {
        let answer = self.tell(&json!({
            "do": "http", "method": method, "path": path, "body": body,
        }));
        let status = answer["status"].as_u64().unwrap();
        assert!((200..300).contains(&status), "{method} {path}: {answer}");
        answer["body"].clone()
    }

    /// Says `text` in `conv`.
    pub(super) fn say(&mut self, conv: &str, text: &str) {
        let answer = self.tell(&json!({ "do": "say", "conv": conv, "text": text }));
        assert_eq!(answer["said"], true);
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Also when a test failed: no client is left running.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The line that says `text` in the conversation `conv`, if it is there.
pub(super) fn line<'a>(state: &'a Value, conv: &str, text: &str) -> Option<&'a Value> {
    lines(state, conv).find(|line| line["text"] == text)
}

/// The lines of the conversation `conv`.
pub(super) fn lines<'a>(state: &'a Value, conv: &str) -> impl Iterator<Item = &'a Value> {
    let conv = conv.to_owned();
    state["conversations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |held| held["id"] == conv.as_str())
        .flat_map(|held| held["lines"].as_array().into_iter().flatten())
}

/// Whether the own line `text` was taken.
pub(super) fn sent(state: &Value, conv: &str, text: &str) -> bool {
    line(state, conv, text).is_some_and(|line| line["state"] == "final" && line["mine"] == true)
}

/// Whether `text` arrived from somebody else.
pub(super) fn arrived(state: &Value, conv: &str, text: &str) -> bool {
    line(state, conv, text).is_some_and(|line| line["mine"] == false && line["hidden"] == false)
}
