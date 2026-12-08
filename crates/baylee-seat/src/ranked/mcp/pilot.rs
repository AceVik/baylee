//! Run the seat worker and a trusted controller on separate private pipes.
use super::{Bootstrap, Event};
use crate::{
    Stats,
    bridge::Played,
    ranked::{Flight, Pilot, Piloted, RankedLink, Seat},
    seat::Outcome,
};
use anyhow::{anyhow, bail};
use baylee_account::ranked::ai::AiKind;
use baylee_core::ids::PlayerId;
use baylee_protocol::v1::{SeatMind, seat_mind};
use serde::Serialize;
use sha2::{Digest as _, Sha256};
use std::{
    fmt::Write as _,
    path::PathBuf,
    process::Stdio,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    process::{Child, ChildStderr, ChildStdin, Command},
};
use zeroize::Zeroizing;

const START: Duration = Duration::from_secs(8);
const END: Duration = Duration::from_secs(5);
const MAX_EVENT: u64 = 4096;
const GAME_LIFETIME: Duration = Duration::from_hours(4);

/// A Model pilot whose approved controller answers through an MCP worker.
pub struct McpPilot {
    worker: PathBuf,
    controller: PathBuf,
    profile: String,
}

impl McpPilot {
    /// Configure the two trusted local executables and Central's model profile.
    ///
    /// # Errors
    /// An executable path is relative or has no file, or the profile is empty.
    pub fn new(worker: PathBuf, controller: PathBuf, profile: String) -> anyhow::Result<Self> {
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
            profile,
        })
    }

    async fn play(&self, link: &mut RankedLink) -> anyhow::Result<Played> {
        // Spawn the trusted worker before asking Central for the 15-second ticket.
        let mut worker = Worker::spawn(&self.worker)?;
        let first = link
            .model_handoff()
            .await?
            .ok_or_else(|| anyhow!("The Ranked assignment has ended."))?;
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
            })
            .await?;
        let Event::Ready { port } = tokio::time::timeout(START, worker.event()).await?? else {
            bail!("The Ranked MCP worker did not announce its listener.");
        };
        let mut controller = invite(&self.controller, port, &code).await?;
        drop(code);
        let played = supervise(link, &mut worker, &mut controller, seat).await;
        if played.is_ok() {
            let _ = tokio::time::timeout(END, controller.wait()).await;
        }
        let _ = controller.kill().await;
        worker.stop().await;
        played
    }
}

impl Pilot for McpPilot {
    fn declared(&self) -> SeatMind {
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

    fn ready(&self) -> Result<(), String> {
        if self.worker.is_file() && self.controller.is_file() {
            Ok(())
        } else {
            Err("The Ranked MCP worker or controller is unavailable.".to_owned())
        }
    }

    fn fly<'a>(&'a self, seat: Seat<'a>) -> Flight<'a> {
        Box::pin(async move {
            Ok(match self.play(seat.link).await {
                Ok(played) => {
                    seat.transcript.write_value(&serde_json::json!({
                        "event": "over",
                        "result": played.result.map(|result| format!("{result:?}")),
                    }));
                    Piloted::Played(Box::new(played))
                }
                Err(error) => Piloted::HandOver(error.to_string()),
            })
        })
    }
}

async fn supervise(
    link: &mut RankedLink,
    worker: &mut Worker,
    controller: &mut Child,
    seat: u8,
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
                let refresh = link
                    .model_handoff()
                    .await?
                    .ok_or_else(|| anyhow!("The Ranked assignment has ended."))?;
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
}

async fn invite(program: &std::path::Path, port: u16, code: &str) -> anyhow::Result<Child> {
    let mut child = process(program)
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
