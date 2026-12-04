//! Sends one Advent door's winning line to a gateway the way the client does,
//! signed in as the account a `.env` file names, and prints the gateway's
//! answer: its status and its body, which says in words why a door was not
//! credited (`baylee-gateway` `routes::advent`). A diagnostic for the official
//! host (owner, 04.12.2026), run on a machine that holds a QA account's file:
//! when the path works, it credits the door to that account at Central.
//!
//! ```text
//! cargo run -p baylee-seat --example advent_probe -- \
//!     --env .env.qa --gateway https://gateway.baylee.app --door 2
//! ```
//!
//! The file is read as the client's `--auto-login-env` reads it
//! (`BAYLEE_AUTO_LOGIN_USERNAME`, `BAYLEE_AUTO_LOGIN_PASSWORD`, or `USERNAME`
//! and `PASSWORD`). The password and the gateway's bearer stay in memory: no
//! argument, file or line of output carries them.

use anyhow::{Context, Result, bail};
use baylee_account::{Account, Endpoint};
use baylee_cards_pool as _;
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_engine::{
    choice::{Pending, PlayerAction, PriorityHold},
    zone::ZoneLocation,
};
use baylee_gamehost::{Session, advent_puzzles::launch_local};
use clap::Parser;
use std::{collections::BTreeMap, path::PathBuf, time::Duration};
use zeroize::Zeroizing;

#[derive(Parser)]
struct Args {
    /// The `.env` file with the account's name and password.
    #[arg(long)]
    env: PathBuf,
    /// The gateway's origin, as the client's lobby holds it.
    #[arg(long)]
    gateway: String,
    /// The door whose winning line is sent (1 or 2).
    #[arg(long)]
    door: u8,
    /// The campaign year.
    #[arg(long, default_value_t = 2026)]
    year: u16,
}

const YOU: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn main() -> Result<()> {
    let args = Args::parse();
    let gateway = args.gateway.trim_end_matches('/').to_owned();
    let actions = match args.door {
        1 => door_one_win()?,
        2 => door_two_win()?,
        door => bail!("only doors 1 and 2 have a known winning line here, not {door}"),
    };
    println!(
        "door {}: a winning line of {} actions, replayed locally",
        args.door,
        actions.len()
    );
    let (username, password) = credentials(&args.env)?;
    let account = Account::login(Endpoint::live(), username, password.to_string(), Vec::new())
        .map_err(|error| anyhow::anyhow!("Central sign-in failed: {error:?}"))?;
    println!("signed in at Central");
    let admission = account
        .admit(&gateway)
        .map_err(|error| anyhow::anyhow!("the gateway did not admit the account: {error:?}"))?;
    println!(
        "admitted at {gateway} (terms still to accept: {:?})",
        admission.terms_stale
    );
    let bearer = Zeroizing::new(format!("Bearer {}", admission.token));
    let body = serde_json::to_vec(&serde_json::json!({
        "year": args.year,
        "door": args.door,
        "actions": actions,
    }))?;
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .new_agent();
    let started = std::time::Instant::now();
    let mut answer = agent
        .post(format!("{gateway}/v1/advent/complete"))
        .header("Content-Type", "application/json")
        .header("Authorization", bearer.as_str())
        .send(&body[..])
        .context("the request to the gateway failed")?;
    let status = answer.status();
    let text = answer
        .body_mut()
        .read_to_string()
        .unwrap_or_else(|error| format!("(body unreadable: {error})"));
    println!(
        "POST /v1/advent/complete -> {status} after {} ms",
        started.elapsed().as_millis()
    );
    println!("{text}");
    Ok(())
}

/// The account's name and password from `path`, read as the client's
/// auto-login reads them.
fn credentials(path: &PathBuf) -> Result<(String, Zeroizing<String>)> {
    let text = Zeroizing::new(
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    );
    let mut vars = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(value);
            vars.insert(key.trim().to_owned(), Zeroizing::new(value.to_owned()));
        }
    }
    let first = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| vars.get(*key).filter(|value| !value.is_empty()))
            .map(|value| Zeroizing::new(value.as_str().to_owned()))
    };
    let username = first(&["BAYLEE_AUTO_LOGIN_USERNAME", "USERNAME"])
        .context("no BAYLEE_AUTO_LOGIN_USERNAME (or USERNAME) in the file")?;
    let password = first(&["BAYLEE_AUTO_LOGIN_PASSWORD", "PASSWORD"])
        .context("no BAYLEE_AUTO_LOGIN_PASSWORD (or PASSWORD) in the file")?;
    Ok((username.as_str().to_owned(), password))
}

fn play(session: &mut Session, trace: &mut Vec<PlayerAction>, action: PlayerAction) -> Result<()> {
    trace.push(action.clone());
    session
        .act(YOU, action)
        .map_err(|error| anyhow::anyhow!("the local replay refused an action: {error:?}"))?;
    if session.needs_pump() {
        let _ = session.pump();
    }
    Ok(())
}

fn mine(session: &Session, name: &str) -> Result<ObjectId> {
    let state = session.state();
    state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            state.object(id).is_some_and(|o| {
                o.controller == YOU && state.names.get(o.characteristics().name) == name
            })
        })
        .with_context(|| format!("no {name} of ours on the battlefield"))
}

fn opened(door: u8) -> Result<Session> {
    let mut session =
        launch_local(door).map_err(|error| anyhow::anyhow!("door {door}: {error:?}"))?;
    session.discard_frames();
    let _ = session.pump();
    Ok(session)
}

fn until(
    session: &mut Session,
    trace: &mut Vec<PlayerAction>,
    done: impl Fn(&Session) -> bool,
) -> Result<()> {
    for _ in 0..200 {
        if done(session) {
            return Ok(());
        }
        play(session, trace, PlayerAction::PassPriority)?;
    }
    bail!("the local replay never reached the expected point")
}

fn over(session: &Session) -> bool {
    matches!(session.pending(), Pending::GameOver(_))
}

/// Door 1: Lightning Bolt at the opponent, the stack let resolve, then
/// Grizzly Bears attacks for the rest (`tests/central/advent_ui/attested.rs`).
fn door_one_win() -> Result<Vec<PlayerAction>> {
    let mut session = opened(1)?;
    let mut trace = Vec::new();
    let mountain = mine(&session, "Mountain")?;
    let bear = mine(&session, "Grizzly Bears")?;
    let bolt = *session
        .state()
        .zones
        .list(ZoneLocation::Hand(YOU))
        .first()
        .context("an empty hand")?;
    let s = &mut session;
    let t = &mut trace;
    play(s, t, PlayerAction::ActivateManaAbility { source: mountain })?;
    play(s, t, PlayerAction::CastSpell { card: bolt })?;
    play(
        s,
        t,
        PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![THEM],
        },
    )?;
    play(
        s,
        t,
        PlayerAction::SetPriorityHold(PriorityHold::UntilStackEmpty { depth: 1 }),
    )?;
    until(s, t, attacking)?;
    play(
        s,
        t,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bear, Defender::Player(THEM))],
        },
    )?;
    until(s, t, over)?;
    Ok(trace)
}

/// Door 2: both Grizzly Bears attack, the opponent's bear blocks one, and
/// Giant Growth lands on the other (`tests/central/advent_ui/attested.rs`).
fn door_two_win() -> Result<Vec<PlayerAction>> {
    let mut session = opened(2)?;
    let mut trace = Vec::new();
    let state = session.state();
    let bears: Vec<ObjectId> = state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            state.object(id).is_some_and(|o| {
                o.controller == YOU && state.names.get(o.characteristics().name) == "Grizzly Bears"
            })
        })
        .collect();
    let forest = mine(&session, "Forest")?;
    let growth = *session
        .state()
        .zones
        .list(ZoneLocation::Hand(YOU))
        .first()
        .context("an empty hand")?;
    let s = &mut session;
    let t = &mut trace;
    until(s, t, attacking)?;
    play(
        s,
        t,
        PlayerAction::DeclareAttackers {
            attackers: bears
                .iter()
                .map(|&bear| (bear, Defender::Player(THEM)))
                .collect(),
        },
    )?;
    until(s, t, |s| !s.state().combat.blockers.is_empty())?;
    let blocked: Vec<ObjectId> = s
        .state()
        .combat
        .blockers
        .iter()
        .map(|b| b.attacker)
        .collect();
    let free = bears
        .into_iter()
        .find(|id| !blocked.contains(id))
        .context("both bears were blocked")?;
    play(s, t, PlayerAction::ActivateManaAbility { source: forest })?;
    play(s, t, PlayerAction::CastSpell { card: growth })?;
    play(
        s,
        t,
        PlayerAction::ChooseTargets {
            objects: vec![free],
            players: Vec::new(),
        },
    )?;
    until(s, t, over)?;
    Ok(trace)
}

fn attacking(session: &Session) -> bool {
    matches!(session.pending(), Pending::ChooseAttackers { .. })
}
