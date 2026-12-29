//! Carries out what an administrator orders from the game client and the
//! gateway cannot do itself on a server under systemd: starting the gateway or
//! its agent anew, and starting a backup. Installed as
//! `/usr/local/sbin/baylee-orders` and run as root by `baylee-orders.path` when
//! an order lies there (`docs/releasing.md` §"Orders from the game client").
//!
//! The gateway faces the internet and starts no program. It writes an order
//! into `/run/baylee-orders/in`, the only place of the two it may write to, and
//! reads the answer in `/run/baylee-orders/out`, which is root's. An order is one
//! of three words; there is no argument, no path and no unit in it. This
//! program trusts none of what it reads:
//!
//! - the file is opened without following a link and without waiting for a
//!   pipe, and has to be a small regular file of the user whose directory it
//!   lies in. Whatever else lies there is removed and logged;
//! - it counts by itself, in a file only root reads, and does no more than
//!   [`RESTARTS`] restarts and [`BACKUPS`] backups an hour;
//! - it waits for nobody: where a deploy or a backup is at work, or a restart
//!   would end a game, it says no. Those rules are `baylee-reboot`'s own
//!   ([`crate::reboot`]), the admission hold among them, so that no game
//!   begins between the count and the restart;
//! - each run lasts at least [`LASTS`]: whoever writes one order after the
//!   other gets one looked at every few seconds, and the units stay far from
//!   the limits at which systemd would give them up.
//!
//! It answers before it stops anything, because the gateway has to have told
//! its administrator and its audit by then.
use crate::{gateway, reboot, settings, sh};
use rustix::fs::OFlags;
use serde_json::{Value, json};
use std::{
    io::{Read as _, Write as _},
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

mod backup;

const TAG: &str = "baylee-orders";
const HOLD_OWNER: &str = "baylee-orders admission hold\n";
/// The most an order may weigh.
const MOST_BYTES: u64 = 1024;
/// So many restarts are made in an hour.
const RESTARTS: usize = 6;
/// So many backups are started in an hour.
const BACKUPS: usize = 3;
/// The least one run of this takes.
const LASTS: Duration = Duration::from_secs(3);
/// How long the gateway has to say that a restart is on its way.
const SAYS_IT: Duration = Duration::from_secs(2);
/// How long the gateway is waited for before admission is opened again.
const COMES_BACK: u32 = 90;

/// Where things lie. The variables move them for this program's tests only.
struct Places {
    /// Where the gateway puts an order.
    orders: PathBuf,
    /// Where the answers go, which only root may write to.
    answers: PathBuf,
    state: PathBuf,
    etc: PathBuf,
    deploy_lock: PathBuf,
    backup_lock: PathBuf,
    lasts: Duration,
    says_it: Duration,
}

impl Places {
    fn here() -> Self {
        let run = PathBuf::from(reboot::var("BAYLEE_ORDERS_RUN", "/run/baylee-orders"));
        let path = |name: &str, default: &str| PathBuf::from(reboot::var(name, default));
        let quick = std::env::var_os("BAYLEE_ORDERS_QUICK").is_some();
        let pace = |pace: Duration| if quick { Duration::ZERO } else { pace };
        Self {
            orders: run.join("in"),
            answers: run.join("out"),
            state: path("BAYLEE_ORDERS_STATE", "/var/lib/baylee-orders"),
            etc: path("BAYLEE_ORDERS_ETC", "/etc/baylee"),
            deploy_lock: path("BAYLEE_ORDERS_DEPLOY_LOCK", reboot::DEPLOY_LOCK),
            backup_lock: path("BAYLEE_ORDERS_BACKUP_LOCK", reboot::BACKUP_LOCK),
            lasts: pace(LASTS),
            says_it: pace(SAYS_IT),
        }
    }

    /// Whose orders are taken: the user root gave the directory to.
    fn from(&self) -> Option<u32> {
        if let Ok(uid) = std::env::var("BAYLEE_ORDERS_FROM_UID") {
            return uid.parse().ok();
        }
        let about = std::fs::symlink_metadata(&self.orders).ok()?;
        about.is_dir().then(|| about.uid())
    }
}

/// What is ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    Agent,
    Gateway,
    Backup,
    /// An order somebody else would take.
    Other,
}

/// Why not, in the words of `baylee_companions::order::Refused`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum No {
    Unknown,
    Busy,
    Operator,
    Games,
    Often,
    Disk,
}

impl No {
    const fn word(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Busy => "busy",
            Self::Operator => "operator",
            Self::Games => "games",
            Self::Often => "often",
            Self::Disk => "disk",
        }
    }
}

/// Takes the order that lies there. With `--release` it opens admission again
/// where an earlier run was cut off before it could (`ExecStopPost=`), and with
/// `--state` it only writes how the backup stands ([`backup`]).
pub fn main(args: &[String]) -> i32 {
    let places = Places::here();
    if args.iter().any(|arg| arg == "--release") {
        if let Some(hold) = reboot::admission_hold(&settings::read(&places.etc.join("gateway.env")))
        {
            reboot::release_hold(&hold, HOLD_OWNER);
        }
        return 0;
    }
    if args.iter().any(|arg| arg == "--state") {
        backup::tell(&places);
        return 0;
    }
    let began = std::time::Instant::now();
    let took = take(&places);
    match &took {
        Ok(None) => {}
        Ok(Some((id, want))) => carry_out(&places, id, *want),
        Err(why) => sh::log(TAG, &format!("no order, and removed: {why}")),
    }
    std::thread::sleep(places.lasts.saturating_sub(began.elapsed()));
    if matches!(took, Ok(Some((_, Want::Backup)))) {
        backup::tell(&places);
    }
    0
}

/// Takes what lies where orders are put; it is gone from there afterwards,
/// whatever it was.
fn take(places: &Places) -> Result<Option<(String, Want)>, &'static str> {
    let path = places.orders.join("order.json");
    let from = places.from().ok_or("there is no directory for orders")?;
    let text = match read(&path, from) {
        Ok(None) => return Ok(None),
        text => text,
    };
    // The directory it lies in is root's to give and cannot be exchanged; a
    // name in it is removed, not what it may point to.
    if std::fs::remove_file(&path).is_err() && std::fs::remove_dir_all(&path).is_err() {
        sh::log(TAG, "what lies there cannot be removed");
    }
    parse(&text?.unwrap_or_default())
        .map(Some)
        .ok_or("it is not one of the orders")
}

fn read(path: &Path, from: u32) -> Result<Option<String>, &'static str> {
    let flags = (OFlags::NOFOLLOW | OFlags::NONBLOCK).bits();
    let file = std::fs::File::options()
        .read(true)
        .custom_flags(flags.cast_signed())
        .open(path);
    let file = match file {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("it cannot be opened as a file"),
    };
    // Asked of what is open, not of the name.
    let about = file.metadata().map_err(|_| "it says nothing of itself")?;
    if !about.is_file() {
        return Err("it is no regular file");
    }
    if about.uid() != from {
        return Err("it is another user's");
    }
    let mut text = String::new();
    file.take(MOST_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| "it is no text")?;
    if text.len() as u64 > MOST_BYTES {
        return Err("it is too large");
    }
    Ok(Some(text))
}

/// `{"id": …, "what": …}` and nothing beside it.
fn parse(text: &str) -> Option<(String, Want)> {
    let whole: Value = serde_json::from_str(text).ok()?;
    let whole = whole.as_object().filter(|whole| whole.len() == 2)?;
    let id = whole.get("id")?.as_str()?;
    let fits =
        (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !fits {
        return None;
    }
    let what = whole.get("what")?;
    let want = if *what == json!("backup") {
        Want::Backup
    } else if *what == json!({"restart": {"part": "agent"}}) {
        Want::Agent
    } else if *what == json!({"restart": {"part": "gateway"}}) {
        Want::Gateway
    } else {
        Want::Other
    };
    Some((id.to_owned(), want))
}

fn carry_out(places: &Places, id: &str, want: Want) {
    let no = |why: No| {
        sh::log(TAG, &format!("{want:?} was ordered: {}", why.word()));
        answer(places, id, Some(why));
    };
    match want {
        Want::Other => no(No::Unknown),
        Want::Backup => match start_backup(places) {
            Ok(()) => {
                sh::log(TAG, "a backup was ordered and is started");
                answer(places, id, None);
            }
            Err(why) => no(why),
        },
        Want::Agent | Want::Gateway => match restart(places, id, want) {
            Ok(()) => {}
            Err(why) => no(why),
        },
    }
}

fn start_backup(places: &Places) -> Result<(), No> {
    let _deploy = reboot::hold(&places.deploy_lock).map_err(|()| No::Busy)?;
    // Asked and let go: the backup takes it itself.
    drop(reboot::hold(&places.backup_lock).map_err(|()| No::Busy)?);
    let unit = backup::unit(&places.etc).ok_or(No::Operator)?;
    if backup::stands(&unit).ok_or(No::Unknown)?.since.is_some() {
        return Err(No::Busy);
    }
    count(places, "backup", BACKUPS)?;
    if sh::ok(Command::new("systemctl").args(["start", "--no-block", &unit])) {
        Ok(())
    } else {
        Err(No::Unknown)
    }
}

/// Starts the gateway anew, or the agent within a gateway that has stored its
/// games. Answers itself, before anything stops.
fn restart(places: &Places, id: &str, want: Want) -> Result<(), No> {
    let _deploy = reboot::hold(&places.deploy_lock).map_err(|()| No::Busy)?;
    let _backup = reboot::hold(&places.backup_lock).map_err(|()| No::Busy)?;
    let configured = settings::read(&places.etc.join("gateway.env"));
    let hold = reboot::admission_hold(&configured)
        .filter(|hold| hold.is_absolute())
        .ok_or(No::Operator)?;
    // Before admission is touched or anything counted.
    if !quiet(places, &configured, "open") {
        return Err(No::Games);
    }
    count(places, "restart", RESTARTS)?;
    if !reboot::claim_hold(&hold, HOLD_OWNER) {
        return Err(No::Busy);
    }
    // Only this answer counts: no game begins after it.
    if !quiet(places, &configured, "held") {
        reboot::release_hold(&hold, HOLD_OWNER);
        return Err(No::Games);
    }
    sh::log(TAG, &format!("{want:?} was ordered and is started anew"));
    answer(places, id, None);
    std::thread::sleep(places.says_it);
    let systemctl = |words: &[&str]| {
        if !sh::ok(Command::new("systemctl").args(words)) {
            sh::log(TAG, &format!("systemctl {} failed", words.join(" ")));
        }
    };
    if want == Want::Agent {
        // The gateway stores its games before their engines go.
        systemctl(&["stop", "baylee-gateway"]);
        systemctl(&["restart", "baylee-agent"]);
        systemctl(&["start", "baylee-gateway"]);
    } else {
        systemctl(&["restart", "baylee-gateway"]);
    }
    let back = (0..COMES_BACK).any(|_| {
        gateway::fetch("health", 2).is_some() || {
            std::thread::sleep(Duration::from_secs(1));
            false
        }
    });
    reboot::release_hold(&hold, HOLD_OWNER);
    sh::log(
        TAG,
        if back {
            "the gateway answers again"
        } else {
            "the gateway does not answer yet"
        },
    );
    Ok(())
}

/// Whether a restart now ends nobody's game and nobody's waiting table, with
/// admission as `admission` says.
fn quiet(places: &Places, configured: &[(String, String)], admission: &str) -> bool {
    let Some(health) = gateway::fetch("health", 5) else {
        return false;
    };
    let field = reboot::counted_games(configured);
    let Some((running, waiting)) = gateway::open_games(&health, field) else {
        return false;
    };
    gateway::health(&health).is_some_and(|(_, _, is)| is == admission)
        && waiting == 0
        && (running == 0 || reboot::all_kept(&places.etc, &places.deploy_lock))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Counts one `what` of this hour, or refuses it as one too many.
fn count(places: &Places, what: &str, most: usize) -> Result<(), No> {
    const HOUR: u64 = 60 * 60;
    let path = places.state.join("count.json");
    let mut counted: Value = std::fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    let now = now();
    let mut times: Vec<u64> = counted[what]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        // A clock that was set back forgets none.
        .filter(|at| now.saturating_sub(*at) < HOUR)
        .collect();
    if times.len() >= most {
        return Err(No::Often);
    }
    times.push(now);
    counted[what] = json!(times);
    // What cannot be counted is not done.
    place(&path, &counted, 0o600).map_err(|_| No::Disk)
}

fn answer(places: &Places, id: &str, refused: Option<No>) {
    let text = json!({"id": id, "refused": refused.map(No::word)});
    if let Err(e) = place(&places.answers.join("answer.json"), &text, 0o644) {
        sh::log(TAG, &format!("the answer cannot be written: {e}"));
    }
}

/// Writes it beside `path`, in a directory of root's, and renames it over.
fn place(path: &Path, value: &Value, mode: u32) -> std::io::Result<()> {
    let new = path.with_extension("new");
    match std::fs::remove_file(&new) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut file = std::fs::File::options()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&new)?;
    file.write_all(value.to_string().as_bytes())?;
    std::fs::rename(&new, path)
}

#[cfg(test)]
mod tests;
