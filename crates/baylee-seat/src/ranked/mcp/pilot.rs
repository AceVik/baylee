//! Run the seat worker and a trusted controller on separate private pipes.
use super::{Bootstrap, Declared, Event};
use crate::{
    Stats,
    bridge::Played,
    ranked::{
        Asking, Flight, Pilot, Piloted, Question, RankedLink, Seat,
        league::{Lease, Purse, fault},
    },
    seat::Outcome,
};
use anyhow::{anyhow, bail};
use baylee_account::ranked::ai::{AiKind, league::Provider};
use baylee_core::ids::PlayerId;
use baylee_protocol::v1::{SeatMind, seat_mind};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{
    fmt::Write as _,
    path::PathBuf,
    process::Stdio,
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    process::{Child, ChildStderr, ChildStdin, Command},
};
use zeroize::Zeroizing;

const START: Duration = Duration::from_secs(8);
const END: Duration = Duration::from_secs(5);
/// A claim is the longest thing a worker says ([`super::CLAIM_CHARS`]).
const MAX_EVENT: u64 = 64 * 1024;
/// The most of the controller's output that is read.
const MAX_SAID: u64 = 4096;
const GAME_LIFETIME: Duration = Duration::from_hours(4);
/// How long a match waits for a place under a shared sign-in.
const PLACE: Duration = Duration::from_secs(20);
/// The first hold-back after a game the controller did not carry to its end.
const HOLD_BACK: Duration = Duration::from_mins(10);
/// The longest hold-back, however many games in a row failed.
const HOLD_BACK_MAX: Duration = Duration::from_hours(4);

/// How long the pilot declines new matches after `failures` consecutive
/// games handed over: ten minutes, doubling per further failure, at most
/// four hours. None before the first failure.
#[must_use]
pub fn hold_back(failures: u32) -> Option<Duration> {
    let doublings = failures.checked_sub(1)?;
    Some(
        HOLD_BACK
            .checked_mul(1_u32.checked_shl(doublings.min(16)).unwrap_or(u32::MAX))
            .map_or(HOLD_BACK_MAX, |wait| wait.min(HOLD_BACK_MAX)),
    )
}

/// The consecutive failures and when the last one ended.
#[derive(Default)]
struct Failures {
    count: u32,
    last: Option<Instant>,
}

impl Failures {
    /// The reason to decline now, or nothing when the pilot may offer.
    fn held(&self, now: Instant) -> Option<String> {
        let wait = hold_back(self.count)?;
        let left = wait
            .checked_sub(now.saturating_duration_since(self.last?))
            .filter(|left| !left.is_zero())?;
        Some(format!(
            "The Ranked MCP controller failed {} game(s) in a row; held back for another {} min.",
            self.count,
            left.as_secs().div_ceil(60)
        ))
    }
}

/// Why a controller could not play a match to its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaveUp {
    /// In a sentence.
    pub why: String,
    /// What keeps its client from any other match too, where it said so.
    pub cause: Option<Cause>,
    /// The UNIX second from which that is over, where it said so.
    pub until: Option<i64>,
}

/// What keeps a client from playing at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// The plan it is signed in to is used up.
    Quota,
    /// Its sign-in was refused.
    SignIn,
}

/// The one line a controller prints when it knows why it stops.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Last {
    /// What keeps its client from playing.
    pub stopped: Cause,
    /// The UNIX second from which that is over, where the client said so.
    #[serde(default)]
    pub until: Option<i64>,
}

/// Why no match is left to play: the link's word when Central gave it to
/// nobody any more.
pub const ENDED: &str = "The Ranked assignment has ended.";

/// What hears the worker's events that are not about the match's running:
/// [`Event::Playing`], [`Event::Note`] and [`Event::Fault`].
pub type Ear<'a> = &'a mut (dyn FnMut(Event) + Send);

/// A Model pilot whose approved controller answers through an MCP worker.
pub struct McpPilot {
    worker: PathBuf,
    controller: PathBuf,
    /// Arguments for the controller process only.
    controller_args: Vec<String>,
    profile: String,
    /// The model the controller CLI runs, when the operator declares it.
    declared: Option<Declared>,
    /// The places under the sign-in it shares, where it shares one.
    shared: Option<(Purse, Provider)>,
    /// How long one question may stay open, where another way follows.
    answer: Option<Duration>,
    failures: Mutex<Failures>,
}

impl McpPilot {
    /// Configure the two trusted local executables and Central's model profile.
    ///
    /// # Errors
    /// An executable path is relative or has no file, or the profile is empty.
    pub fn new(
        worker: PathBuf,
        controller: PathBuf,
        controller_args: Vec<String>,
        profile: String,
    ) -> anyhow::Result<Self> {
        if !worker.is_absolute()
            || !worker.is_file()
            || !controller.is_absolute()
            || !controller.is_file()
            || profile.trim().is_empty()
        {
            bail!("The Ranked MCP pilot needs two installed executables and a model profile.");
        }
        Ok(Self {
            worker,
            controller,
            controller_args,
            profile,
            declared: None,
            shared: None,
            answer: None,
            failures: Mutex::new(Failures::default()),
        })
    }

    /// Counts its matches among those of every AI that plays under the same
    /// sign-in to `provider`: it offers only while a place in `purse` is
    /// free, and holds one while it plays.
    #[must_use]
    pub fn sharing(mut self, purse: Purse, provider: Provider) -> Self {
        self.shared = Some((purse, provider));
        self
    }

    /// Gives the seat up once a question stayed open for `answer`, for whoever
    /// plays on after it.
    #[must_use]
    pub const fn within(mut self, answer: Duration) -> Self {
        self.answer = Some(answer);
        self
    }

    /// Whether a place is free, where the sign-in is shared.
    fn free(&self) -> bool {
        self.shared.as_ref().is_none_or(|(purse, provider)| {
            purse
                .allowed(*provider)
                .is_none_or(|places| purse.lease(*provider, places).is_some())
        })
    }

    /// A place for one match. Two AIs may have offered on the last one: the
    /// later waits a moment, then plays without, since it has no other way
    /// and its opponent sits at the table.
    async fn place(&self) -> Option<Lease> {
        let (purse, provider) = self.shared.as_ref()?;
        let end = Instant::now() + PLACE;
        loop {
            let lease = purse.lease(*provider, purse.allowed(*provider)?);
            if lease.is_some() {
                return lease;
            }
            if Instant::now() >= end {
                tracing::warn!("every place under the sign-in is taken; this match plays beside");
                return None;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    /// Declare the model behind the controller CLI (issue #596): the seat
    /// then declares itself `llm_cli` with this tool, model and effort.
    ///
    /// # Errors
    /// The declaration is incomplete or `baylee_protocol::mind::fault`
    /// refuses it.
    pub fn declaring(
        mut self,
        tool: &str,
        model: &str,
        effort: Option<&str>,
    ) -> anyhow::Result<Self> {
        self.declared = Some(
            Declared {
                provider: tool.to_owned(),
                model: model.to_owned(),
                effort: effort.unwrap_or_default().to_owned(),
            }
            .checked()
            .map_err(|why| anyhow!(why))?,
        );
        Ok(self)
    }

    fn settle(&self, played: bool) {
        let mut failures = self
            .failures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if played {
            *failures = Failures::default();
        } else {
            failures.count = failures.count.saturating_add(1);
            failures.last = Some(Instant::now());
        }
    }

    /// Plays the match over `link` to its end, `extra` said to the model
    /// after the controller's own instructions, `ear` told what the worker
    /// says besides.
    ///
    /// # Errors
    /// Why it was not played to its end, and whether that holds for others.
    pub async fn attempt(
        &self,
        link: &mut RankedLink,
        extra: Option<String>,
        ear: Ear<'_>,
    ) -> Result<Played, GaveUp> {
        let mut said = None;
        self.play(link, extra, ear, &mut said)
            .await
            .map_err(|error| GaveUp {
                why: error.to_string(),
                cause: said.as_ref().map(|last: &Last| last.stopped),
                until: said.and_then(|last| last.until),
            })
    }

    async fn play(
        &self,
        link: &mut RankedLink,
        extra: Option<String>,
        ear: Ear<'_>,
        said: &mut Option<Last>,
    ) -> anyhow::Result<Played> {
        // Spawn the trusted worker before asking Central for the 15-second ticket.
        let mut worker = Worker::spawn(&self.worker)?;
        let first = link.model_handoff().await?.ok_or_else(|| anyhow!(ENDED))?;
        let seat = first.handoff.seat;
        let code = enrollment_token()?;
        let digest = hex(Sha256::digest(code.as_bytes()).as_slice());
        let expires_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs()
            .saturating_add(GAME_LIFETIME.as_secs());
        worker
            .write(&Bootstrap {
                central_origin: first.relay_origin,
                bind: "127.0.0.1:0".parse().expect("loopback"),
                enrollment_sha256: digest,
                expires_unix,
                handoff: first.handoff,
                declared: self.declared.clone(),
                answer_secs: self.answer.map(|answer| answer.as_secs()),
            })
            .await?;
        let Event::Ready { port } = tokio::time::timeout(START, worker.event()).await?? else {
            bail!("The Ranked MCP worker did not announce its listener.");
        };
        let mut controller =
            invite(&self.controller, &self.controller_args, port, &code, extra).await?;
        drop(code);
        let output = controller.stdout.take();
        let played = supervise(link, &mut worker, &mut controller, seat, ear).await;
        if played.is_ok() {
            let _ = tokio::time::timeout(END, controller.wait()).await;
        } else if let Some(output) = output {
            // It says so before it ends; one that still runs says nothing.
            let mut text = String::new();
            let _ = tokio::time::timeout(
                Duration::from_secs(1),
                output.take(MAX_SAID).read_to_string(&mut text),
            )
            .await;
            *said = text
                .lines()
                .find_map(|line| serde_json::from_str(line).ok());
        }
        let _ = controller.kill().await;
        worker.stop().await;
        played
    }
}

impl std::fmt::Display for GaveUp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for GaveUp {}

impl McpPilot {
    /// The configuration of a controller that is this crate's own
    /// (`baylee-mcp-codex play --config <file>`): it also answers questions.
    fn config(&self) -> Option<&str> {
        match &self.controller_args[..] {
            [play, flag, config] if play == "play" && flag == "--config" => Some(config),
            _ => None,
        }
    }
}

impl Pilot for McpPilot {
    fn declared(&self) -> SeatMind {
        if let Some(declared) = &self.declared {
            return declared.mind();
        }
        SeatMind {
            kind: seat_mind::Kind::Mcp.into(),
            ..Default::default()
        }
    }

    fn kind(&self) -> AiKind {
        AiKind::Model
    }

    fn profile(&self) -> String {
        format!("model:{}", self.profile)
    }

    fn asks(&self) -> bool {
        self.config().is_some() && self.ready().is_ok()
    }

    fn ask(&self, question: Question) -> Option<Asking> {
        let (controller, config) = (self.controller.clone(), PathBuf::from(self.config()?));
        Some(Box::pin(async move {
            super::controller::run(&controller, "ask", &config, Some(&question)).await
        }))
    }

    fn ready(&self) -> Result<(), String> {
        if !(self.worker.is_file() && self.controller.is_file()) {
            return Err("The Ranked MCP worker or controller is unavailable.".to_owned());
        }
        let failures = self
            .failures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        failures.held(Instant::now()).map_or(Ok(()), Err)?;
        if self.free() {
            Ok(())
        } else {
            Err("other AIs have every place under the sign-in".to_owned())
        }
    }

    fn fly<'a>(&'a self, seat: Seat<'a>) -> Flight<'a> {
        Box::pin(async move {
            let _place = self.place().await;
            let extra = seat.guidance.as_deref().map(crate::llm::prompt::guided);
            let courier = seat.courier.clone();
            let model = self
                .declared
                .as_ref()
                .map_or_else(|| self.profile.clone(), |declared| declared.model.clone());
            let mut ear = |event: Event| {
                if let (Event::Fault { claim }, Some(courier)) = (event, &courier) {
                    courier.fault(fault::of_claim(courier.match_id(), &claim, &model));
                }
            };
            Ok(match self.attempt(seat.link, extra, &mut ear).await {
                Ok(played) => {
                    seat.transcript.write_value(&serde_json::json!({
                        "event": "over",
                        "result": played.result.map(|result| format!("{result:?}")),
                    }));
                    self.settle(true);
                    Piloted::Played(Box::new(played))
                }
                Err(error) => {
                    self.settle(false);
                    Piloted::HandOver(error.why)
                }
            })
        })
    }
}

async fn supervise(
    link: &mut RankedLink,
    worker: &mut Worker,
    controller: &mut Child,
    seat: u8,
    ear: Ear<'_>,
) -> anyhow::Result<Played> {
    loop {
        let event = tokio::select! {
            biased;
            event = worker.event() => event?,
            _ = controller.wait() => tokio::time::timeout(Duration::from_secs(1), worker.event()).await
                .map_err(|_| anyhow!("The Ranked MCP controller exited before the game ended."))??,
        };
        match event {
            Event::Failed { reason } => {
                bail!("The Ranked MCP worker stopped: {}", reason.message())
            }
            Event::TicketNeeded => {
                let refresh = link.model_handoff().await?.ok_or_else(|| anyhow!(ENDED))?;
                worker.write(&refresh.handoff).await?;
            }
            Event::Ended {
                result,
                dials,
                counts,
            } => {
                let outcome = match result.winner {
                    None => Outcome::Draw,
                    Some(winner) if winner.includes(PlayerId::new(seat), None) => Outcome::Won,
                    Some(_) => Outcome::Lost,
                };
                let mut stats = Stats {
                    questions: counts.decisions,
                    refused_by_table: counts.refused,
                    turns: counts.turns,
                    outcome: Some(outcome),
                    ..Stats::default()
                };
                stats.answered.mind = counts.accepted;
                return Ok(Played {
                    stats,
                    result: Some(result),
                    dials,
                    fallbacks: Vec::new(),
                    reports: None,
                });
            }
            Event::Ready { .. } => bail!("The Ranked MCP worker repeated its startup message."),
            event @ (Event::Playing { .. } | Event::Note { .. } | Event::Fault { .. }) => {
                ear(event);
            }
        }
    }
}

struct Worker {
    child: Child,
    input: ChildStdin,
    status: BufReader<ChildStderr>,
    line: Vec<u8>,
}

impl Worker {
    fn spawn(program: &std::path::Path) -> anyhow::Result<Self> {
        let mut child = process(program)
            .arg("--ranked")
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| anyhow!("Could not start the Ranked MCP worker."))?;
        let input = child
            .stdin
            .take()
            .ok_or_else(|| anyhow!("The worker has no control input."))?;
        let status = BufReader::new(
            child
                .stderr
                .take()
                .ok_or_else(|| anyhow!("The worker has no status pipe."))?,
        );
        Ok(Self {
            child,
            input,
            status,
            line: Vec::new(),
        })
    }

    async fn write(&mut self, frame: &impl Serialize) -> anyhow::Result<()> {
        write_line(&mut self.input, frame).await
    }

    async fn event(&mut self) -> anyhow::Result<Event> {
        let remaining = (MAX_EVENT + 1).saturating_sub(self.line.len() as u64);
        (&mut self.status)
            .take(remaining)
            .read_until(b'\n', &mut self.line)
            .await
            .map_err(|_| anyhow!("The Ranked MCP worker's status pipe closed."))?;
        if self.line.len() as u64 > MAX_EVENT {
            bail!("The Ranked MCP worker's status line exceeded its size limit.");
        }
        let event = serde_json::from_slice(&self.line)
            .map_err(|_| anyhow!("The Ranked MCP worker ended without a valid status frame."));
        self.line.clear();
        event
    }

    async fn stop(mut self) {
        drop(self.input);
        if tokio::time::timeout(END, self.child.wait()).await.is_err() {
            let _ = self.child.kill().await;
        }
    }
}

#[derive(Serialize)]
struct Invitation<'a> {
    mcp_url: String,
    enrollment_url: String,
    enrollment_token: &'a str,
    /// What the account's administrator asks of its model, where they do, and
    /// the notes of a model that played before it: text to add after the
    /// controller's own instructions, never in their place.
    #[serde(skip_serializing_if = "Option::is_none")]
    guidance: Option<String>,
}

async fn invite(
    program: &std::path::Path,
    args: &[String],
    port: u16,
    code: &str,
    guidance: Option<String>,
) -> anyhow::Result<Child> {
    let mut child = process(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| anyhow!("Could not start the Ranked MCP controller."))?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| anyhow!("The controller has no private invitation input."))?;
    let mcp_url = format!("http://127.0.0.1:{port}/mcp/seat");
    let enrollment_url = format!("{mcp_url}/enroll");
    write_line(
        &mut input,
        &Invitation {
            mcp_url,
            enrollment_url,
            enrollment_token: code,
            guidance,
        },
    )
    .await?;
    Ok(child)
}

fn process(program: &std::path::Path) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    command
}

async fn write_line(pipe: &mut ChildStdin, message: &impl Serialize) -> anyhow::Result<()> {
    let mut bytes = Zeroizing::new(serde_json::to_vec(message)?);
    bytes.push(b'\n');
    tokio::time::timeout(START, pipe.write_all(&bytes))
        .await?
        .map_err(|_| anyhow!("A private Ranked MCP control pipe closed."))
}

fn enrollment_token() -> anyhow::Result<Zeroizing<String>> {
    let mut bytes = Zeroizing::new([0_u8; 32]);
    getrandom::fill(bytes.as_mut())
        .map_err(|_| anyhow!("Could not generate an enrollment credential."))?;
    Ok(Zeroizing::new(hex(bytes.as_ref())))
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hold_back_starts_at_ten_minutes_doubles_and_stops_at_four_hours() {
        assert_eq!(hold_back(0), None);
        assert_eq!(hold_back(1), Some(Duration::from_mins(10)));
        assert_eq!(hold_back(2), Some(Duration::from_mins(20)));
        assert_eq!(hold_back(3), Some(Duration::from_mins(40)));
        assert_eq!(hold_back(6), Some(HOLD_BACK_MAX), "10 * 2^5 min is capped");
        assert_eq!(hold_back(5), Some(Duration::from_mins(160)));
        assert_eq!(hold_back(7), Some(HOLD_BACK_MAX));
        assert_eq!(hold_back(u32::MAX), Some(HOLD_BACK_MAX));
    }

    #[test]
    fn a_failure_holds_the_pilot_back_until_the_wait_has_passed() {
        let start = Instant::now();
        let mut failures = Failures::default();
        assert!(failures.held(start).is_none());
        failures.count = 1;
        failures.last = Some(start);
        let why = failures.held(start + Duration::from_mins(1)).unwrap();
        assert!(why.contains("9 min"), "{why}");
        assert!(failures.held(start + Duration::from_mins(10)).is_none());
        failures.count = 2;
        assert!(failures.held(start + Duration::from_mins(10)).is_some());
        assert!(failures.held(start + Duration::from_mins(20)).is_none());
    }

    #[test]
    fn a_played_game_clears_the_count() {
        let current = std::env::current_exe().unwrap();
        let pilot =
            McpPilot::new(current.clone(), current, Vec::new(), "fixture".to_owned()).unwrap();
        assert_eq!(pilot.ready(), Ok(()));
        pilot.settle(false);
        assert!(pilot.ready().is_err());
        pilot.settle(true);
        assert_eq!(pilot.ready(), Ok(()));
    }

    /// An AI of its own and a league AI count each other's matches.
    #[tokio::test]
    async fn a_shared_sign_in_has_one_count_of_places() {
        let dir = crate::ranked::league::purse::tests::dir();
        let league = Purse::open(&dir.0).unwrap();
        let current = std::env::current_exe().unwrap();
        let pilot = McpPilot::new(current.clone(), current, Vec::new(), "p".to_owned())
            .unwrap()
            .sharing(Purse::open(&dir.0).unwrap(), Provider::Openai);
        let lease = |places| league.lease(Provider::Openai, places);
        let playing = lease(1).unwrap();
        assert_eq!(pilot.ready(), Ok(()), "no league AI has named a number");
        league.allow(Provider::Openai, 1);
        assert!(pilot.ready().unwrap_err().contains("place"));
        league.allow(Provider::Openai, 2);
        assert_eq!(pilot.ready(), Ok(()));
        let own = pilot.place().await;
        assert!(own.is_some() && lease(2).is_none(), "both are taken");
        drop(own);
        assert!(lease(2).is_some());
        drop(playing);
    }

    #[test]
    fn a_declared_model_makes_the_seat_an_llm_cli_and_a_bad_one_is_refused() {
        let current = std::env::current_exe().unwrap();
        let make = || McpPilot::new(current.clone(), current.clone(), Vec::new(), "p".to_owned());
        let plain = make().unwrap();
        assert_eq!(plain.declared().kind, i32::from(seat_mind::Kind::Mcp));
        let pilot = make()
            .unwrap()
            .declaring("codex", "gpt-6.1-terra", Some("low"))
            .unwrap();
        let mind = pilot.declared();
        assert_eq!(mind.kind, i32::from(seat_mind::Kind::LlmCli));
        assert_eq!(
            (&*mind.provider, &*mind.model, &*mind.effort),
            ("codex", "gpt-6.1-terra", "low")
        );
        assert!(make().unwrap().declaring("codex", "a://b", None).is_err());
        assert!(make().unwrap().declaring("codex", "", None).is_err());
    }
}
