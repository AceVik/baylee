//! Offline G3 puzzle evaluation and a separate decision export for authored positions.
use anyhow::{Context as _, Result, ensure};
use baylee_cards_pool as _;
use baylee_core::ids::PlayerId;
use baylee_core::preset::GamePreset;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::Victor;
use baylee_gamehost::{Session, advent_puzzles as advent};
use baylee_train::authored;
use baylee_train::features4::SourceKind4;
use baylee_train::netplay4::{BatchLimits4, BatchedNet4, CatalogPolicy4, NetPlayer4, PolicyMode4};
use baylee_train_ops::files::{atomic_json, sha256};
use clap::Parser;
use serde_json::{Value, json};
use std::io::BufRead as _;
use std::path::PathBuf;
use std::sync::Arc;

mod calendar;
mod tap_equivalence;
mod timing;
mod waste;

#[derive(Parser)]
struct Args {
    /// Full fixed-depth G3 export, with its exact card catalog.
    #[arg(long)]
    model: PathBuf,
    /// Fresh local directory. Keep traces private and outside the source tree.
    #[arg(long)]
    out: PathBuf,
    #[arg(long, value_delimiter = ',', default_value = "3,5,7,11")]
    depths: Vec<u8>,
    /// Also save the accepted player actions for analysis, separate from the scores.
    #[arg(long)]
    traces: bool,
    /// Instead of Advent, read paths to individually authored positions from stdin,
    /// one per line. Each position starts in first main with a fresh seat at each depth.
    #[arg(long)]
    authored: bool,
    /// Trusted Daily or Weekly evidence manifest. Never starts an online attempt.
    #[arg(long, conflicts_with_all = ["authored", "timing_pairs", "traces"])]
    calendar: Option<PathBuf>,
    /// Verify pairs of authored continuations and capture the priority
    /// menu at each divergence. Never reads the calendar or its traces.
    #[arg(long, conflicts_with_all = ["authored", "traces", "depths"])]
    timing_pairs: Option<PathBuf>,
    /// Compare the first differing single-choice actions in authored win/loss traces.
    #[arg(long, conflicts_with_all = ["authored", "calendar", "timing_pairs", "traces", "depths"])]
    choice_pairs: Option<PathBuf>,
    /// Ordered pins for phase-bound opening pairs. All rows must use this protocol.
    #[arg(long, requires = "choice_pairs")]
    opening_bindings: Option<PathBuf>,
    /// Ordered pins for strict `sol_scenario_v1` openings. No legacy or alias rows.
    #[arg(long, requires = "choice_pairs", conflicts_with = "opening_bindings")]
    scenario_bindings: Option<PathBuf>,
    /// Check for avoidable mana expiry on the rejected branch of fit choices only.
    #[arg(long, requires = "choice_pairs", conflicts_with_all = ["authored", "calendar", "timing_pairs", "traces", "depths"])]
    verify_mana_waste: bool,
}

const SEAT: PlayerId = PlayerId::new(0);
const TEAMS: [Option<u8>; 2] = [None, None];

#[derive(Default)]
struct Trace {
    actions: Vec<PlayerAction>,
    choices: usize,
    observations: usize,
}

fn play(
    net: &mut NetPlayer4,
    session: &mut Session,
    trace: &mut Trace,
    action_limit: usize,
) -> Result<bool> {
    session.discard_frames();
    // The puzzle player sees only seat zero's views, including its visible hand.
    // Supplying the preset would also supply library information.
    net.init_own_seat(SEAT, &[], &TEAMS)?;
    loop {
        if let Pending::GameOver(result) = session.pending() {
            return Ok(result.winner == Some(Victor::Player(SEAT)));
        }
        ensure!(trace.observations < 4096, "engine step limit");
        net.observe(&session.observe_view_with_context(SEAT))?;
        trace.observations += 1;
        if session.needs_pump() {
            session.pump_at_most(1);
            continue;
        }
        ensure!(trace.actions.len() < action_limit, "action limit");
        let (pending, view) = session
            .view_for_with_context(SEAT)
            .context("no player question")?;
        let answer = net.act_strict_raw(&view, &pending, &TEAMS)?;
        session
            .act_slice(SEAT, answer.action.clone(), 0)
            .map_err(anyhow::Error::msg)?;
        trace.choices += usize::from(answer.provenance.source == SourceKind4::Net);
        trace.actions.push(answer.action);
    }
}

enum Puzzle {
    Door(u8),
    Calendar(Box<calendar::Task>),
    Position {
        name: String,
        digest: String,
        preset: Box<GamePreset>,
    },
}

impl Puzzle {
    fn launch(&self) -> Result<Session> {
        match self {
            Self::Door(door) => Ok(advent::launch_local(*door)?),
            Self::Calendar(task) => task.launch(),
            Self::Position { preset, .. } => Session::new(preset).context("invalid position"),
        }
    }

    fn verify(&self, actions: &[PlayerAction]) -> Result<bool> {
        if let Self::Door(door) = self {
            return Ok(advent::verify_solution(*door, actions)?);
        }
        Ok(self.position_winner(actions)? == Some(Victor::Player(SEAT)))
    }

    fn position_winner(&self, actions: &[PlayerAction]) -> Result<Option<Victor>> {
        let mut game = self.launch()?;
        game.discard_frames();
        let _ = game.pump();
        for action in actions {
            ensure!(
                !matches!(game.pending(), Pending::GameOver(_)),
                "action beyond end"
            );
            game.act(SEAT, action.clone()).map_err(anyhow::Error::msg)?;
            if game.needs_pump() {
                let _ = game.pump();
            }
        }
        let Pending::GameOver(result) = game.pending() else {
            anyhow::bail!("authored puzzle replay did not finish")
        };
        Ok(result.winner)
    }

    fn details(&self) -> Result<(String, Value)> {
        Ok(match self {
            Self::Calendar(task) => task.details(),
            Self::Door(door) => {
                let meta = advent::meta(*door).context("invalid Advent door")?;
                (
                    format!("door-{door:02}"),
                    json!({"door":door,"difficulty":meta.difficulty,"title":meta.title.de}),
                )
            }
            Self::Position { name, digest, .. } => (
                format!("position-{digest}"),
                json!({"title":name,"sha256":digest}),
            ),
        })
    }
}

fn trial(model: &Arc<BatchedNet4>, args: &Args, puzzle: &Puzzle, depth: u8) -> Result<Value> {
    let mut net = NetPlayer4::shared(model)
        .with_thinking_steps(depth)?
        .with_policy_mode(PolicyMode4::Raw)
        .with_temperature(0.0);
    net.set_strict_raw();
    let mut session = puzzle.launch()?;
    let mut trace = Trace::default();
    let calendar = matches!(puzzle, Puzzle::Calendar(_));
    let action_limit = if calendar {
        baylee_train::challenges::Limits::default().answers as usize
    } else {
        advent::MAX_SOLUTION_ACTIONS
    };
    let result = play(&mut net, &mut session, &mut trace, action_limit);
    let (key, mut row) = puzzle.details()?;
    row["depth"] = json!(depth);
    row["actions"] = json!(trace.actions.len());
    row["neural_choices"] = json!(trace.choices);
    row["observations"] = json!(trace.observations);
    row["rule_refs_left_out"] = json!(net.rule_refs_left_out());
    match result {
        Ok(won) => {
            let verified = puzzle.verify(&trace.actions).map_err(|error| {
                if calendar {
                    anyhow::anyhow!("calendar replay failed")
                } else {
                    error
                }
            })?;
            ensure!(won == verified, "disagreement on replay of {key} K{depth}");
            row["solved"] = json!(verified);
            if calendar {
                row["turn"] = json!(session.state().turn.number);
            }
            if let Pending::GameOver(end) = session.pending() {
                row["result"] = json!(end);
            }
        }
        Err(_) if calendar => {
            row["error"] = json!("incomplete calendar trial");
        }
        Err(error) => {
            row["error"] = json!(format!("{error:#}"));
        }
    }
    if args.traces {
        atomic_json(
            &args.out.join(format!("{key}-k{depth}.json")),
            &trace.actions,
        )?;
    }
    Ok(row)
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(!args.out.exists(), "use a fresh directory");
    let tasks = args.calendar.as_deref().map(calendar::read).transpose()?;
    let pairs = if let Some(path) = &args.timing_pairs {
        Some((timing::prepare(path, None)?, timing::Mode::Timing, false))
    } else if let Some(path) = &args.choice_pairs {
        Some((
            if let Some(pins) = &args.scenario_bindings {
                timing::prepare_scenarios(path, pins)?
            } else {
                timing::prepare(path, args.opening_bindings.as_deref())?
            },
            timing::Mode::Choice,
            args.verify_mana_waste,
        ))
    } else {
        None
    };
    let model = BatchedNet4::load_served(
        &args.model,
        BatchLimits4::for_rows(1),
        CatalogPolicy4::Exact,
        1,
    )?;
    let id = model.model_identity();
    ensure!(
        id.uses_g3_depths() && id.encoder_version == 11,
        "expected G3 with Encoder11"
    );
    for (i, &depth) in args.depths.iter().enumerate() {
        ensure!(
            [3, 5, 7, 11].contains(&depth) && !args.depths[..i].contains(&depth),
            "invalid or repeated depth"
        );
    }
    let mut directory = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        directory.mode(0o700);
    }
    directory.create(&args.out)?;
    if let Some((pairs, mode, verify_mana)) = pairs {
        return timing::export(&model, pairs, &args.out, mode, verify_mana);
    }
    let mut report = json!({"model":id,"depths":args.depths,"policy":"strict_raw","authored":args.authored,
        "temperature":0,"catalog":"exact","initial_deck_known":false,"calendar":tasks.is_some(),
        "evaluator":baylee_build::COMMIT,"rows":[]});
    let path = args.out.join("report.json");
    atomic_json(&path, &report)?;
    let mut errors = 0;
    let mut score = |puzzle: &Puzzle, depth| -> Result<()> {
        let row = trial(&model, &args, puzzle, depth)?;
        errors += usize::from(row.get("error").is_some());
        println!("{row}");
        report["rows"]
            .as_array_mut()
            .context("missing rows")?
            .push(row);
        report["calls"] = json!(model.by_depth());
        atomic_json(&path, &report)
    };
    if let Some(tasks) = tasks {
        for task in tasks {
            let puzzle = Puzzle::Calendar(Box::new(task));
            for &depth in &args.depths {
                score(&puzzle, depth)?;
            }
        }
    } else if args.authored {
        let mut seen = std::collections::BTreeSet::new();
        for line in std::io::stdin().lock().lines() {
            let file = PathBuf::from(line?);
            let digest = sha256(&file)?;
            ensure!(seen.insert(digest.clone()), "duplicate puzzle");
            let (name, preset) = authored::read(&file)?;
            ensure!(sha256(&file)? == digest, "input changed");
            let puzzle = Puzzle::Position {
                name,
                digest,
                preset: Box::new(preset),
            };
            for &depth in &args.depths {
                score(&puzzle, depth)?;
            }
        }
        ensure!(!seen.is_empty(), "expected an authored position");
    } else {
        for &depth in &args.depths {
            for door in 1..=advent::DOORS {
                score(&Puzzle::Door(door), depth)?;
            }
        }
    }
    ensure!(errors == 0, "{errors} incomplete trials, see report");
    Ok(())
}
