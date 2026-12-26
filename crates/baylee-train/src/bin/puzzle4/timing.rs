//! Evidence for distinct priority decisions of a hand-authored puzzle.
//! Keep actions, future views and the preset out of the neural inputs.
use std::collections::BTreeSet;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context as _, Result, ensure};
use baylee_core::ids::PlayerId;
use baylee_driver::rowdump::{RowReader, TensorData};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::Victor;
use baylee_train::features4::{SourceKind4, encode_executed_action4};
use baylee_train::netplay4::{BatchedNet4, NetPlayer4, PolicyMode4, capture::RowCapture4};
use baylee_train_ops::files::{atomic_json, hex, sha256};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{Puzzle, SEAT, TEAMS, advent, authored};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    split: String,
    position: PathBuf,
    win: PathBuf,
    loss: PathBuf,
    #[serde(default)]
    additional_losses: Vec<PathBuf>,
}

fn witness(puzzle: &Puzzle, path: &Path, winner: PlayerId) -> Result<Vec<PlayerAction>> {
    let actions: Vec<PlayerAction> = serde_json::from_slice(&std::fs::read(path)?)?;
    ensure!(
        (1..=advent::MAX_SOLUTION_ACTIONS).contains(&actions.len()),
        "invalid witness length"
    );
    ensure!(
        !actions.iter().any(PlayerAction::is_automation_setting),
        "automated trace"
    );
    ensure!(
        puzzle.position_winner(&actions)? == Some(Victor::Player(winner)),
        "wrong outcome for {}",
        path.display()
    );
    Ok(actions)
}

fn divergence(win: &[PlayerAction], loss: &[PlayerAction]) -> Result<usize> {
    let at = win
        .iter()
        .zip(loss)
        .position(|(a, b)| a != b)
        .context("no divergence")?;
    contrast(&win[at], &loss[at])?;
    Ok(at)
}

fn contrast<'a>(good: &'a PlayerAction, bad: &'a PlayerAction) -> Result<(bool, &'a PlayerAction)> {
    use PlayerAction::{ActivateManaAbility, PassPriority};
    match (good, bad) {
        (PassPriority, tap @ ActivateManaAbility { .. }) => Ok((true, tap)),
        (tap @ ActivateManaAbility { .. }, PassPriority) => Ok((false, tap)),
        _ => anyhow::bail!("expected a pass and a mana activation"),
    }
}

fn inputs(path: &Path, count: usize) -> Result<Value> {
    let mut reader = RowReader::new(File::open(path)?)?;
    let row = reader.next_row()?.context("missing capture")?;
    ensure!(
        reader.next_row()?.is_none()
            && row.meta.candidates as usize == count
            && row.meta.k == 3
            && row.meta.graph == 3,
        "unexpected policy calls"
    );
    let mut tensors = serde_json::Map::new();
    for t in row.tensors {
        let (dtype, data) = match t.data {
            TensorData::F32(v) => ("f32", json!(v)),
            TensorData::I64(v) => ("i64", json!(v)),
            TensorData::Bool(v) => ("bool", json!(v)),
        };
        let tensor = json!({"dims": t.dims, "dtype": dtype, "data": data});
        ensure!(tensors.insert(t.name, tensor).is_none(), "duplicate tensor");
    }
    Ok(Value::Object(tensors))
}

fn capture(
    model: &Arc<BatchedNet4>,
    puzzle: &Puzzle,
    file: &Path,
    prefix: &[PlayerAction],
    good: &PlayerAction,
    bad: &PlayerAction,
) -> Result<Value> {
    let mut session = puzzle.launch()?;
    session.discard_frames();
    ensure!(!session.needs_pump(), "expected initial solver priority");
    let mut net = NetPlayer4::shared(model)
        .with_thinking_steps(3)?
        .with_policy_mode(PolicyMode4::Raw)
        .with_temperature(0.0);
    net.set_strict_raw();
    net.init_own_seat(SEAT, &[], &TEAMS)?;
    // Match blind play's observation cadence, including the house actions.
    // Only the shared history is visible. The decision graph reads the
    // recurrent state, which advances solely through observe().
    let mut previous = prefix.iter();
    let mut observations = 0;
    loop {
        ensure!(observations < 4096, "unreached priority window");
        net.observe(&session.observe_view_with_context(SEAT))?;
        observations += 1;
        if session.needs_pump() {
            session.pump_at_most(1);
        } else if let Some(action) = previous.next() {
            session
                .act_slice(SEAT, action.clone(), 0)
                .map_err(anyhow::Error::msg)?;
        } else {
            break;
        }
    }
    let (pending, view) = session.view_for_with_context(SEAT).context("no question")?;
    ensure!(
        matches!(pending, Pending::Priority { .. })
            && view.owed.is_none()
            && view.casting.is_none(),
        "not ordinary priority"
    );
    net.set_capture(Some(RowCapture4::create(file, &json!({}))?));
    // Capture the group decision before strict play's second call(s)
    // choosing a physical member among interchangeable mana sources.
    // The session never applies this proposal.
    let answer = net.act_detailed(&view, &pending, &TEAMS);
    net.set_capture(None).context("capture lost")?.finish()?;
    ensure!(
        answer.provenance.source == SourceKind4::Net && net.rule_refs_left_out() == 0,
        "need a complete neural decision"
    );
    let (_, menu) = net.policy_encoding(&view, &pending, &TEAMS);
    let index = |action| {
        encode_executed_action4(&menu, &pending, action)
            .map(|t| usize::from(t.single_idx))
            .context("missing action")
    };
    let pass = index(&PlayerAction::PassPriority)?;
    // The full menu can also offer casting before paying. That action
    // has no measured outcome here. Keep it visible but unlabelled.
    let (prefer_pass, tap) = contrast(good, bad)?;
    let tap = index(tap)?;
    ensure!(pass != tap, "pass and tap share a candidate");
    Ok(
        json!({"pass":pass,"taps":[tap],"baseline":index(&answer.action)?,
        "prefer_pass":prefer_pass,"tensors":inputs(file,menu.candidates.len())?}),
    )
}

pub(super) fn export(model: &Arc<BatchedNet4>, input: &Path, out: &Path) -> Result<()> {
    let base = input.parent().context("no manifest directory")?;
    let pairs: Vec<Pair> = serde_json::from_slice(&std::fs::read(input)?)?;
    let mut seen = BTreeSet::new();
    let mut menus = BTreeSet::new();
    let mut coverage = BTreeSet::new();
    let mut rows = Vec::new();
    for pair in pairs {
        ensure!(
            matches!(pair.split.as_str(), "fit" | "dev"),
            "unknown split"
        );
        let file = base.join(pair.position);
        let digest = sha256(&file)?;
        let (name, preset) = authored::read(&file)?;
        ensure!(digest == sha256(&file)?, "input changed");
        // A new name or different whitespace does not make a new task.
        ensure!(
            seen.insert(serde_json::to_vec(&preset)?),
            "duplicate position"
        );
        let puzzle = Puzzle::Position {
            name,
            digest: digest.clone(),
            preset: Box::new(preset),
        };
        let good = witness(&puzzle, &base.join(pair.win), SEAT)?;
        let mut windows = BTreeSet::new();
        for loss in std::iter::once(pair.loss).chain(pair.additional_losses) {
            let bad = witness(&puzzle, &base.join(&loss), PlayerId::new(1))?;
            let at = divergence(&good, &bad).with_context(|| loss.display().to_string())?;
            ensure!(
                windows.insert(at),
                "repeated decision in {}",
                file.display()
            );
            let raw = out.join(format!("{}.rows", rows.len()));
            let mut row = capture(model, &puzzle, &raw, &good[..at], &good[at], &bad[at])
                .with_context(|| format!("{} at action {at}", file.display()))?;
            let menu = hex(&Sha256::digest(serde_json::to_vec(&row["tensors"])?));
            ensure!(menus.insert(menu.clone()), "repeated neural inputs");
            row["split"] = json!(pair.split);
            row["position_sha256"] = json!(digest);
            row["decision_sha256"] = json!(menu);
            row["prefix_len"] = json!(at);
            rows.push(row);
        }
        ensure!(windows.contains(&0), "need a first-decision comparison");
        coverage.insert((pair.split, good[0] == PlayerAction::PassPriority));
    }
    ensure!(
        coverage.len() == 4,
        "both timing directions needed in both splits"
    );
    let id = model.model_identity();
    let source = id
        .source_checkpoint_sha256
        .as_deref()
        .context("missing checkpoint digest")?;
    atomic_json(
        &out.join("pairs.json"),
        &json!({"contract":"sol_timing_v2",
        "source_sha256":source,"rows":rows}),
    )
}

#[cfg(test)]
mod tests {
    use super::{PlayerAction, Result, contrast, divergence};
    use crate::Args;
    use clap::Parser as _;

    #[test]
    fn timing_requires_distinct_opposite_choices() -> Result<()> {
        let pass = PlayerAction::PassPriority;
        let tap = serde_json::from_str(r#"{"ActivateManaAbility":{"source":1}}"#)?;
        let cast = serde_json::from_str(r#"{"CastSpell":{"card":2}}"#)?;
        assert_eq!(contrast(&pass, &tap)?, (true, &tap));
        assert_eq!(contrast(&tap, &pass)?, (false, &tap));
        assert!(contrast(&pass, &pass).is_err());
        assert!(contrast(&tap, &tap).is_err());
        assert!(contrast(&pass, &cast).is_err());
        Ok(())
    }

    #[test]
    fn compare_only_the_first_difference_after_a_shared_line() -> Result<()> {
        let pass = PlayerAction::PassPriority;
        let tap: PlayerAction = serde_json::from_str(r#"{"ActivateManaAbility":{"source":1}}"#)?;
        let cast = serde_json::from_str(r#"{"CastSpell":{"card":2}}"#)?;
        let win = [pass.clone(), pass.clone(), tap.clone(), cast];
        assert_eq!(divergence(&win, &[pass.clone(), pass.clone(), pass])?, 2);
        assert_eq!(divergence(&win, std::slice::from_ref(&tap))?, 0);
        assert!(divergence(&win, &win[..2]).is_err());
        assert!(divergence(&win, &win).is_err());
        assert!(divergence(&win, &[win[3].clone(), tap]).is_err());
        Ok(())
    }

    #[test]
    fn timing_and_blind_evaluation_are_separate_modes() {
        let args = [
            "puzzle4",
            "--model",
            "net",
            "--out",
            "new",
            "--timing-pairs",
            "manifest",
        ];
        assert!(Args::try_parse_from(args).is_ok());
        for flag in ["--authored", "--traces", "--depths=3"] {
            assert!(Args::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }
}
