//! Stream eval4 tables. A bad input invalidates the run before publication.
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::{
    Session,
    record::{self, Line, Source},
};
use baylee_train::convert4::{RolloutStepSidecar4, distill_labels::DistillStep4};
use baylee_train::failure_terminal::sha;
use baylee_train::features4::{PendingKind4, SourceKind4};
use baylee_view::PlayerView;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub(super) struct Run {
    pub seeds: Vec<u64>,
    pub excluded: Vec<usize>,
    pub metadata_sha256: String,
    pub model: serde_json::Value,
    pub thinking_steps: u64,
}

#[derive(Deserialize)]
struct Game {
    seed: u64,
    focal_seat: u8,
    shard: String,
    offset: u64,
    len: u64,
    record_sha256: String,
    source_run_sha256: String,
    complete: bool,
    capped: bool,
    fallback_answers: u64,
    refused_answers: u64,
    fallback_events: Vec<serde::de::IgnoredAny>,
    distill_sidecar: Vec<DistillStep4>,
    rollout_sidecar: Vec<RolloutStepSidecar4>,
}

type Choice<'a> = Option<(&'a Pending, &'a PlayerAction, bool)>;

/// Visits authorized E11 observations in table order. Only actual decisions
/// carry an answer. Its flag distinguishes a net choice from a forced step.
/// Paired games can have the same seed, but never the same (seed, seat).
pub(super) fn visit(
    dir: &Path,
    mut on_frame: impl FnMut(u64, &PlayerView, Choice<'_>),
) -> Result<Run> {
    let metadata = std::fs::read(dir.join("run.json"))?;
    let run: serde_json::Value = serde_json::from_slice(&metadata)?;
    ensure!(
        run["run"] == "eval4-rollout"
            && run["model_identity"]["encoder_version"] == 11
            && run["deck_split"] == "train"
            && run["policy_mode"] == "raw"
            && run["random_policy"] == false
            && run["temperature"].as_f64() == Some(0.0)
            && run["distill"]["contract"] == "bundle_distillation_v1"
            && run["search"]["selection"]["rule"] == "measure",
        "expected raw E11 training-deck eval4 distillation with measured search"
    );
    let run_hash = sha(&metadata);
    let mut seeds = Vec::new();
    let mut excluded = Vec::new();
    let mut trajectories = BTreeSet::new();
    let index = BufReader::new(File::open(dir.join("games.jsonl"))?);
    for (i, row) in index.lines().enumerate() {
        let line = i + 1;
        let game: Game =
            serde_json::from_str(&row?).with_context(|| format!("games.jsonl line {line}"))?;
        ensure!(
            game.source_run_sha256 == run_hash,
            "wrong run at line {line}"
        );
        if !game.complete
            || game.capped
            || game.fallback_answers != 0
            || game.refused_answers != 0
            || !game.fallback_events.is_empty()
        {
            excluded.push(line);
            eprintln!(
                "priority4: skipping line {line}, seed {} (complete={}, capped={}, fallbacks={}, refusals={}, events={})",
                game.seed,
                game.complete,
                game.capped,
                game.fallback_answers,
                game.refused_answers,
                game.fallback_events.len()
            );
            continue;
        }
        let seats: BTreeSet<_> = game.distill_sidecar.iter().map(|s| s.seat).collect();
        ensure!(
            seats.contains(&game.focal_seat),
            "missing focal seat at line {line}"
        );
        for &seat in &seats {
            ensure!(
                trajectories.insert((game.seed, seat)),
                "duplicate seed {} seat {seat}",
                game.seed
            );
        }
        replay(dir, &game, &seats, &mut on_frame)
            .with_context(|| format!("games.jsonl line {line}, seed {}", game.seed))?;
        seeds.push(game.seed);
    }
    ensure!(
        !seeds.is_empty(),
        "no clean complete games in {}",
        dir.display()
    );
    Ok(Run {
        seeds,
        excluded,
        metadata_sha256: run_hash,
        model: run["model_identity"].clone(),
        thinking_steps: run["thinking_steps"]
            .as_u64()
            .context("missing model depth")?,
    })
}

// Keep raw line offsets for binding both sidecars. The mana census reader
// discards these offsets when it deserializes a member.
fn member(dir: &Path, game: &Game) -> Result<Vec<u8>> {
    let name = Path::new(&game.shard);
    ensure!(
        name.file_name() == Some(name.as_os_str()),
        "invalid shard name"
    );
    ensure!(game.len <= 128 * 1024 * 1024, "oversize record");
    let mut file = File::open(dir.join("records").join(name))?;
    file.seek(SeekFrom::Start(game.offset))?;
    let mut bytes = Vec::new();
    GzDecoder::new(file.take(game.len))
        .take(512 * 1024 * 1024)
        .read_to_end(&mut bytes)?;
    ensure!(sha(&bytes) == game.record_sha256, "record digest mismatch");
    Ok(bytes)
}

fn check(session: &Session, hash: &str, seen: Option<&str>) -> Result<()> {
    ensure!(
        hash == format!("{:016x}", session.snapshot_hash()),
        "engine hash mismatch"
    );
    if let Some(expected) = seen {
        ensure!(
            expected == format!("{:016x}", record::seen(session.state())),
            "board hash mismatch"
        );
    }
    Ok(())
}

fn net_choice(
    n: u64,
    step: &DistillStep4,
    rollout: &RolloutStepSidecar4,
    pending: &Pending,
    action: &PlayerAction,
) -> Result<bool> {
    match (rollout.provenance.source, &step.label) {
        (SourceKind4::Forced, None) => Ok(false),
        (SourceKind4::Net, Some(label)) => {
            ensure!(
                label.pending_kind == PendingKind4::of(pending) as u8,
                "wrong question at input {n}"
            );
            if matches!(pending, Pending::Priority { .. } | Pending::YesNo { .. }) {
                ensure!(
                    label.net_action.as_ref() == Some(action),
                    "wrong neural action at input {n}"
                );
            }
            Ok(true)
        }
        _ => anyhow::bail!("unverified neural provenance at input {n}"),
    }
}

fn replay(
    dir: &Path,
    game: &Game,
    seats: &BTreeSet<u8>,
    on_frame: &mut impl FnMut(u64, &PlayerView, Choice<'_>),
) -> Result<()> {
    let bytes = member(dir, game)?;
    let mut lines = bytes.split_inclusive(|&byte| byte == b'\n');
    let header = lines.next().context("missing header")?;
    let Line::Header {
        record,
        preset,
        hash,
        seen,
        ..
    } = serde_json::from_slice(header)?
    else {
        anyhow::bail!("expected a record header");
    };
    ensure!(
        record == record::RECORD_VERSION && preset.seed == game.seed,
        "wrong version or seed"
    );
    ensure!(
        seats.iter().all(|&s| usize::from(s) < preset.seats.len()),
        "invalid neural seat"
    );
    let mut session = Session::new(&preset).context("could not build session")?;
    check(&session, &hash, seen.as_deref()).context("initial state")?;
    for seat in 0..preset.seats.len() {
        session.take_over(PlayerId::new(u8::try_from(seat)?));
    }
    ensure!(
        game.distill_sidecar.len() == game.rollout_sidecar.len(),
        "sidecar lengths differ"
    );
    let mut steps = game.distill_sidecar.iter().zip(&game.rollout_sidecar);
    // Retaining every historical view of a shrinking stack would use
    // quadratic memory. Only the current observation is needed.
    session.discard_frames();
    let mut offset = header.len();
    let mut ended = false;
    for (index, line) in lines.enumerate() {
        ensure!(!ended, "trailing record after game end");
        let start = offset;
        offset += line.len();
        let (n, at, seat, by, action, hash, seen) = match serde_json::from_slice(line)? {
            Line::Input {
                n,
                at,
                seat,
                by,
                action,
                hash,
                seen,
                ..
            } => (n, at, seat, by, action, hash, seen),
            Line::Chair { .. } => continue,
            Line::End { .. } => {
                ended = true;
                continue;
            }
            _ => anyhow::bail!("unexpected record line {index}"),
        };
        ensure!(
            n == index as u64 && usize::from(seat) < preset.seats.len(),
            "invalid input {n}"
        );
        let player = PlayerId::new(seat);
        for &observer in seats {
            let id = PlayerId::new(observer);
            if observer != seat {
                on_frame(game.seed, &session.observe_view_with_context(id), None);
                continue;
            }
            ensure!(by == Source::Seat, "uncontrolled neural input {n}");
            let (pending, view) = session
                .view_for_with_context(id)
                .context("missing neural question")?;
            let (step, rollout) = steps.next().context("missing sidecar entry")?;
            ensure!(
                step.seat == seat
                    && step.record_byte_offset == start
                    && step.decision_seq == session.decision_seq(),
                "misaligned sidecar at input {n}"
            );
            let net = net_choice(n, step, rollout, &pending, &action)?;
            on_frame(game.seed, &view, Some((&pending, &action, net)));
        }
        session.tell_time(at);
        session
            .act_slice(player, action, 0)
            .map_err(|e| anyhow::anyhow!("refused input {n}: {e}"))?;
        check(&session, &hash, seen.as_deref()).with_context(|| format!("after input {n}"))?;
    }
    ensure!(
        ended && matches!(session.pending(), Pending::GameOver(_)),
        "nonterminal record"
    );
    ensure!(steps.next().is_none(), "unused sidecar entries");
    Ok(())
}
