//! Evidence for distinct decisions of a hand-authored puzzle.
//! Keep actions, future views and the preset out of the neural inputs.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context as _, Result, ensure};
use baylee_core::ids::PlayerId;
use baylee_driver::rowdump::{RowReader, TensorData};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::Victor;
use baylee_train::features4::{
    EncodedCandidates4, HeadKind4, SourceKind4, encode_executed_action4,
};
use baylee_train::netplay4::{
    BatchedNet4, FallbackReason4, NetPlayer4, PolicyMode4, capture::RowCapture4,
};
use baylee_train_ops::files::{atomic_json, hex, sha256};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{Puzzle, SEAT, TEAMS, advent, authored};

mod mana_binding;
mod opening;
mod scenario;
mod tap;

pub(super) use scenario::prepare_scenarios;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Timing,
    Choice,
}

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

fn witness(
    puzzle: &Puzzle,
    path: &Path,
    winner: PlayerId,
    mode: Mode,
    pin: Option<&str>,
) -> Result<Vec<PlayerAction>> {
    let actions = read_actions(path, mode, pin)?;
    ensure!(
        puzzle.position_winner(&actions)? == Some(Victor::Player(winner)),
        "wrong outcome for {}",
        path.display()
    );
    Ok(actions)
}

fn read_actions(path: &Path, mode: Mode, pin: Option<&str>) -> Result<Vec<PlayerAction>> {
    let bytes = std::fs::read(path)?;
    if let Some(expected) = pin {
        ensure!(
            hex(&Sha256::digest(&bytes)) == expected,
            "opening witness changed"
        );
    }
    let actions: Vec<PlayerAction> = serde_json::from_slice(&bytes)?;
    ensure!(
        (1..=advent::MAX_SOLUTION_ACTIONS).contains(&actions.len()),
        "invalid witness length"
    );
    ensure!(
        !actions.iter().any(PlayerAction::is_automation_setting),
        "automated trace"
    );
    ensure!(
        mode == Mode::Timing || !actions.contains(&PlayerAction::Concede),
        "concession in {}",
        path.display()
    );
    Ok(actions)
}

fn divergence(win: &[PlayerAction], loss: &[PlayerAction], mode: Mode) -> Result<usize> {
    let at = win
        .iter()
        .zip(loss)
        .position(|(a, b)| a != b)
        .context("no divergence")?;
    if mode == Mode::Timing {
        contrast(&win[at], &loss[at])?;
    }
    Ok(at)
}

// ChooseObjects is also a spelling of an object target. Normalize before
// matching so even a non-representative member of a target group is found.
// Never use the encoder's approximate first-target or unordered-pile matches.
fn choice_index(
    menu: &EncodedCandidates4,
    pending: &Pending,
    action: &PlayerAction,
) -> Option<usize> {
    let target;
    let action = match (pending, action) {
        (Pending::ChooseTargets { .. }, PlayerAction::ChooseObjects { objects }) => {
            target = PlayerAction::ChooseTargets {
                objects: objects.clone(),
                players: Vec::new(),
            };
            &target
        }
        (_, PlayerAction::ChooseTargetBatch { .. }) => return None,
        _ => action,
    };
    let index = usize::from(encode_executed_action4(menu, pending, action)?.single_idx);
    let candidate = menu.candidates.get(index)?;
    if candidate.action.as_ref() == Some(action) {
        return Some(index);
    }
    if candidate.group_object_ids.is_empty() || matches!(action, PlayerAction::Arrange { .. }) {
        return None;
    }
    if let PlayerAction::ChooseTargets { objects, players } = action
        && (objects.len() != 1
            || !players.is_empty()
            || !candidate.group_object_ids.contains(&objects[0]))
    {
        return None;
    }
    Some(index)
}

fn choice_indices(
    menu: &EncodedCandidates4,
    pending: &Pending,
    good: &PlayerAction,
    bad: &PlayerAction,
) -> Result<(usize, usize), &'static str> {
    if menu.head != HeadKind4::SingleChoice {
        return Err("not_single_choice");
    }
    if menu.candidates.len() < 2 {
        return Err("no_group_choice");
    }
    let preferred = choice_index(menu, pending, good).ok_or("unrepresented_preferred")?;
    let rejected = choice_index(menu, pending, bad).ok_or("unrepresented_rejected")?;
    if preferred == rejected {
        return Err("same_candidate");
    }
    // The intrinsic mana shortcut and an indexed activation can dispatch
    // the same ability, even when both have their own menu entries.
    for (a, b) in [(preferred, rejected), (rejected, preferred)] {
        let mana = &menu.candidates[a];
        let indexed = &menu.candidates[b];
        if let (
            Some(PlayerAction::ActivateManaAbility { source }),
            Some(PlayerAction::ActivateAbility { source: other, .. }),
        ) = (&mana.action, &indexed.action)
            && (source == other
                || mana.group_object_ids.contains(other)
                || indexed.group_object_ids.contains(source))
        {
            return Err("mana_shortcut_alias");
        }
    }
    Ok((preferred, rejected))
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

enum Capture {
    Row {
        data: Value,
        expiry: Option<(u32, u32)>,
    },
    Skipped(Value),
}

// A choice of a group of similar lands does not identify a physical source.
// In particular never assign one member's observed outcome to the entire group.
pub(super) fn exact_tap(menu: &EncodedCandidates4, rejected: usize, bad: &PlayerAction) -> bool {
    let Some(candidate) = menu.candidates.get(rejected) else {
        return false;
    };
    if !candidate.group_object_ids.is_empty() || candidate.action.as_ref() != Some(bad) {
        return false;
    }
    match bad {
        PlayerAction::ActivateManaAbility { .. } => true,
        // Only a possible tap here. The replay verifies this exact ability and its cost.
        PlayerAction::ActivateAbility { ability_index, .. } => {
            candidate.entity_idx >= 0
                && candidate.ability_idx == i64::from(*ability_index)
                && menu
                    .candidates
                    .iter()
                    .filter(|c| c.action.as_ref() == Some(bad))
                    .count()
                    == 1
        }
        _ => false,
    }
}

// A rejected witness contributes at most one divergence. Treat even alternate
// branches of one puzzle as sharing a budget, ordered by the winning prefix,
// so adding witnesses cannot multiply the credit for saving mana.
#[derive(Default)]
struct ManaBudget {
    turns: BTreeMap<u32, u32>,
    game: u32,
}

impl ManaBudget {
    fn charge_milli(&mut self, turn: u32, units: u32) -> u32 {
        let spent = self.turns.entry(turn).or_default();
        let debit = units
            .saturating_mul(2)
            .min(20 - *spent)
            .min(500 - self.game);
        *spent += debit;
        self.game += debit;
        debit
    }
}

struct Contrast<'a> {
    prefix: &'a [PlayerAction],
    preferred_line: &'a [PlayerAction],
    rejected_line: &'a [PlayerAction],
    verify_mana: bool,
}

fn observe_prefix(
    net: &mut NetPlayer4,
    session: &mut baylee_gamehost::Session,
    prefix: &[PlayerAction],
) -> Result<()> {
    // Match blind play's observation cadence, including the house actions.
    // Only the shared history is visible. The decision graph reads the
    // recurrent state, which advances solely through observe().
    let mut previous = prefix.iter();
    let mut observations = 0;
    loop {
        ensure!(observations < 4096, "unreached decision");
        net.observe(&session.observe_view_with_context(SEAT))?;
        observations += 1;
        if session.needs_pump() {
            session.pump_at_most(1);
        } else if let Some(action) = previous.next() {
            session
                .act_slice(SEAT, action.clone(), 0)
                .map_err(anyhow::Error::msg)?;
        } else {
            return Ok(());
        }
    }
}

fn timing_row(
    menu: &EncodedCandidates4,
    pending: &Pending,
    view: &baylee_view::PlayerView,
    good: &PlayerAction,
    bad: &PlayerAction,
) -> Result<Value> {
    ensure!(
        matches!(pending, Pending::Priority { .. })
            && view.owed.is_none()
            && view.casting.is_none(),
        "not ordinary priority"
    );
    // Other legal actions stay visible but unlabelled.
    let (prefer_pass, tap) = contrast(good, bad)?;
    let index = |action| {
        encode_executed_action4(menu, pending, action)
            .map(|t| usize::from(t.single_idx))
            .context("missing action")
    };
    let pass = index(&PlayerAction::PassPriority)?;
    let tap = index(tap)?;
    ensure!(pass != tap, "pass and tap share a candidate");
    Ok(json!({"pass":pass,"taps":[tap],"prefer_pass":prefer_pass}))
}

fn capture(
    model: &Arc<BatchedNet4>,
    puzzle: &Puzzle,
    file: &Path,
    comparison: &Contrast<'_>,
    mode: Mode,
    pins: Option<&opening::Pins>,
) -> Result<Capture> {
    let opening = pins.map(opening::Pins::binding);
    let good = comparison
        .preferred_line
        .first()
        .context("missing preferred action")?;
    let bad = comparison
        .rejected_line
        .first()
        .context("missing rejected action")?;
    let mut session = puzzle.launch()?;
    session.discard_frames();
    ensure!(!session.needs_pump(), "expected initial solver priority");
    let mut net = NetPlayer4::shared(model)
        .with_thinking_steps(3)?
        .with_policy_mode(PolicyMode4::Raw)
        .with_temperature(0.0);
    net.set_strict_raw();
    net.init_own_seat(SEAT, &[], &TEAMS)?;
    observe_prefix(&mut net, &mut session, comparison.prefix)?;
    let (pending, view) = session.view_for_with_context(SEAT).context("no question")?;
    if let Some(binding) = opening {
        opening::check_view(binding, &view, &pending)?;
    }
    let (_, menu) = net.policy_encoding(&view, &pending, &TEAMS);
    let check_alias = matches!(pins, Some(opening::Pins::Legacy(_))) && menu.candidates.len() == 3;
    if opening.is_some() && !check_alias {
        opening::check_menu(&menu, good, bad)?;
    }
    let kind = format!("{:?}", menu.pending_kind);
    let skip =
        |reason: &str| Capture::Skipped(json!({"kind":kind,"reason":reason,"head":menu.head}));
    let mut check_tap = false;
    let mut row = match mode {
        Mode::Timing => timing_row(&menu, &pending, &view, good, bad)?,
        Mode::Choice => {
            let (preferred, rejected) = match choice_indices(&menu, &pending, good, bad) {
                Ok(pair) => pair,
                Err(reason) => return Ok(skip(reason)),
            };
            check_tap = *good == PlayerAction::PassPriority && exact_tap(&menu, rejected, bad);
            let mut row = json!({"preferred":preferred,"rejected":rejected,"kind":kind});
            if check_alias {
                let alias = tap::certify(
                    puzzle,
                    comparison,
                    &menu,
                    &view,
                    &pending,
                    (preferred, rejected),
                )?;
                row["tap_alias"] = json!(alias);
            }
            row
        }
    };
    net.set_capture(Some(RowCapture4::create(file, &json!({}))?));
    // Capture the group decision before strict play's second call(s)
    // choosing a physical member among interchangeable mana sources.
    // The session never applies this proposal.
    let answer = net.act_detailed(&view, &pending, &TEAMS);
    net.set_capture(None).context("capture lost")?.finish()?;
    if mode == Mode::Choice
        && (answer.provenance.source == SourceKind4::Forced
            || net
                .last_fallback()
                .is_some_and(|f| f.reason == FallbackReason4::UnsupportedChoice))
    {
        std::fs::remove_file(file)?;
        return Ok(skip("forced_or_unsupported"));
    }
    ensure!(
        answer.provenance.source == SourceKind4::Net && net.rule_refs_left_out() == 0,
        "need a complete neural decision"
    );
    let baseline = encode_executed_action4(&menu, &pending, &answer.action)
        .context("missing baseline")?
        .single_idx;
    ensure!(
        baseline == answer.target.single_idx,
        "mismatched policy label"
    );
    row["baseline"] = json!(baseline);
    row["tensors"] = inputs(file, menu.candidates.len())?;
    if let Some(binding) = opening {
        opening::check_capture(binding, &row["tensors"])?;
    }
    // The policy has already finished. Only now follow the rejected actions
    // from the exact state that supplied the shortlist and recurrent inputs.
    let expiry = if comparison.verify_mana && check_tap {
        super::waste::expired(&mut session, comparison.rejected_line)
    } else {
        None
    };
    Ok(Capture::Row { data: row, expiry })
}

struct Start {
    pair: Pair,
    digest: String,
    puzzle: Puzzle,
    opening: Option<opening::Pins>,
}

pub(super) struct Prepared<'a> {
    base: &'a Path,
    starts: Vec<Start>,
}

impl Prepared<'_> {
    fn check_mode(&self, mode: Mode, verify_mana: bool) -> Result<()> {
        ensure!(
            !verify_mana || mode == Mode::Choice,
            "mana evidence needs choice pairs"
        );
        if self.starts.iter().any(|start| start.opening.is_some()) {
            ensure!(
                mode == Mode::Choice && self.starts.iter().all(|start| start.opening.is_some()),
                "opening pins require a fully bound choice export"
            );
        }
        Ok(())
    }
}

// Reject invalid starts anywhere in the manifest before loading the model.
// Retain the exact presets we checked. No continuation is opened here.
pub(super) fn prepare<'a>(input: &'a Path, pins: Option<&Path>) -> Result<Prepared<'a>> {
    let base = input.parent().context("no manifest directory")?;
    let pairs: Vec<Pair> = serde_json::from_slice(&std::fs::read(input)?)?;
    let mut bindings = if let Some(path) = pins {
        let rows: Vec<opening::Binding> = serde_json::from_slice(&std::fs::read(path)?)?;
        ensure!(
            !rows.is_empty() && rows.len() == pairs.len(),
            "one binding per opening required"
        );
        Some(rows.into_iter())
    } else {
        None
    };
    let mut seen = BTreeSet::new();
    let mut starts = Vec::with_capacity(pairs.len());
    for pair in pairs {
        ensure!(
            matches!(pair.split.as_str(), "fit" | "dev"),
            "unknown split"
        );
        let file = base.join(&pair.position);
        let opening = bindings
            .as_mut()
            .map(|rows| rows.next().context("missing opening binding"))
            .transpose()?;
        let (name, preset, digest) = if let Some(binding) = &opening {
            ensure!(
                pair.additional_losses.is_empty(),
                "unbound additional losses"
            );
            opening::read(binding, &file, &pair.split)?
        } else {
            let digest = sha256(&file)?;
            let (name, preset) = authored::read(&file)?;
            (name, preset, digest)
        };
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
        starts.push(Start {
            pair,
            digest,
            puzzle,
            opening: opening.map(opening::Pins::Legacy),
        });
    }
    Ok(Prepared { base, starts })
}

pub(super) fn export(
    model: &Arc<BatchedNet4>,
    prepared: Prepared<'_>,
    out: &Path,
    mode: Mode,
    verify_mana: bool,
) -> Result<()> {
    prepared.check_mode(mode, verify_mana)?;
    let mut menus = BTreeSet::new();
    let mut coverage = BTreeSet::new();
    let mut rows = Vec::new();
    let mut skipped = Vec::new();
    let Prepared { base, starts } = prepared;
    for Start {
        pair,
        digest,
        puzzle,
        opening,
    } in starts
    {
        let file = base.join(pair.position);
        let pin = opening.as_ref().map(opening::Pins::binding);
        let good = witness(
            &puzzle,
            &base.join(pair.win),
            SEAT,
            mode,
            pin.map(|b| b.win_sha256.as_str()),
        )?;
        let mut windows = BTreeSet::new();
        let mut expiry = BTreeMap::new();
        for loss in std::iter::once(pair.loss).chain(pair.additional_losses) {
            let bad = witness(
                &puzzle,
                &base.join(&loss),
                PlayerId::new(1),
                mode,
                pin.map(|b| b.loss_sha256.as_str()),
            )?;
            let at = divergence(&good, &bad, mode).with_context(|| loss.display().to_string())?;
            ensure!(pin.is_none() || at == 0, "late divergence in bound opening");
            ensure!(
                windows.insert(at),
                "repeated decision in {}",
                file.display()
            );
            let raw = out.join(format!("{}.rows", rows.len()));
            let comparison = Contrast {
                prefix: &good[..at],
                preferred_line: &good[at..],
                rejected_line: &bad[at..],
                verify_mana: verify_mana && pair.split == "fit",
            };
            let result = capture(model, &puzzle, &raw, &comparison, mode, opening.as_ref())
                .with_context(|| format!("{} at action {at}", file.display()))?;
            let mut row = match result {
                Capture::Skipped(mut info) => {
                    ensure!(pin.is_none(), "bound opening is no longer representable");
                    info["split"] = json!(pair.split);
                    info["position_sha256"] = json!(digest);
                    info["prefix_len"] = json!(at);
                    eprintln!("skipped {info}");
                    skipped.push(info);
                    continue;
                }
                Capture::Row {
                    data,
                    expiry: proof,
                } => {
                    if let Some((turn, units)) = proof {
                        expiry.insert(at, (rows.len(), turn, units));
                    }
                    data
                }
            };
            let menu = hex(&Sha256::digest(serde_json::to_vec(&row["tensors"])?));
            ensure!(menus.insert(menu.clone()), "repeated neural inputs");
            row["split"] = json!(pair.split);
            row["position_sha256"] = json!(digest);
            row["decision_sha256"] = json!(menu);
            row["prefix_len"] = json!(at);
            if let Some(opening::Pins::Scenario(pins)) = &opening {
                // Lineage stays outside the model inputs and the choice labels.
                row["scenario_binding"] = serde_json::to_value(pins)?;
            }
            rows.push(row);
            if mode == Mode::Choice || at == 0 {
                coverage.insert((
                    pair.split.clone(),
                    mode == Mode::Timing && good[0] == PlayerAction::PassPriority,
                ));
            }
        }
        annotate_expiry(&mut rows, expiry);
        if mode == Mode::Timing {
            ensure!(windows.contains(&0), "need a first-decision comparison");
        }
    }
    write_pairs(
        model,
        out,
        mode,
        verify_mana,
        coverage.len(),
        &skipped,
        rows,
    )
}

// One budget per puzzle, even when its losing witnesses arrived out of order.
fn annotate_expiry(rows: &mut [Value], expiry: BTreeMap<usize, (usize, u32, u32)>) {
    let mut budget = ManaBudget::default();
    for (index, turn, units) in expiry.into_values() {
        let row = &mut rows[index];
        row["mana_waste"] = json!({
            "turn": turn, "units": units, "tap": row["rejected"], "pass": row["preferred"],
            "milli": budget.charge_milli(turn, units)
        });
    }
}

fn write_pairs(
    model: &BatchedNet4,
    out: &Path,
    mode: Mode,
    verify_mana: bool,
    coverage: usize,
    skipped: &[Value],
    rows: Vec<Value>,
) -> Result<()> {
    let mut output = match mode {
        Mode::Timing => {
            ensure!(
                coverage == 4,
                "both timing directions needed in both splits"
            );
            json!({"contract":"sol_timing_v2"})
        }
        Mode::Choice => {
            ensure!(coverage == 2, "need accepted comparisons in fit and dev");
            json!({"contract":"sol_choice_v1","skipped":skipped})
        }
    };
    let id = model.model_identity();
    let source = id
        .source_checkpoint_sha256
        .as_deref()
        .context("missing checkpoint digest")?;
    output["source_sha256"] = json!(source);
    if mode == Mode::Choice {
        mana_binding::bind(&mut output, source, &rows, verify_mana)?;
    }
    output["rows"] = Value::Array(rows);
    atomic_json(&out.join("pairs.json"), &output)
}

#[cfg(test)]
mod tests {
    use super::{Mode, Pending, PlayerAction, Result, choice_indices, contrast, divergence};
    use crate::{Args, SEAT};
    use baylee_core::ids::ObjectId;
    use baylee_train::features4::{Candidate4, EncodedCandidates4, HeadKind4, PendingKind4};
    use clap::Parser as _;

    #[test]
    fn expiry_budget_spans_windows_and_turns() {
        let mut budget = super::ManaBudget::default();
        assert_eq!(budget.charge_milli(1, 3), 6);
        assert_eq!(budget.charge_milli(1, 9), 14);
        assert_eq!(budget.charge_milli(1, 1), 0);
        for turn in 2..=25 {
            assert_eq!(budget.charge_milli(turn, u32::MAX), 20);
        }
        assert_eq!(budget.charge_milli(26, 1), 0);
        assert_eq!(super::ManaBudget::default().charge_milli(1, 1), 2);
    }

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
        assert_eq!(
            divergence(
                &win,
                &[pass.clone(), pass.clone(), pass.clone()],
                Mode::Timing
            )?,
            2
        );
        assert_eq!(
            divergence(&win, std::slice::from_ref(&tap), Mode::Timing)?,
            0
        );
        for mode in [Mode::Timing, Mode::Choice] {
            assert!(divergence(&win, &win[..2], mode).is_err());
            assert!(divergence(&win, &win, mode).is_err());
        }
        let loss = [pass, win[3].clone(), tap];
        assert!(divergence(&win, &loss, Mode::Timing).is_err());
        assert_eq!(divergence(&win, &loss, Mode::Choice)?, 1);
        Ok(())
    }

    fn menu(pending: &Pending, actions: &[PlayerAction]) -> EncodedCandidates4 {
        EncodedCandidates4 {
            head: HeadKind4::SingleChoice,
            pending_kind: PendingKind4::of(pending),
            min_choices: 1,
            max_choices: 1,
            candidates: actions
                .iter()
                .map(|action| Candidate4 {
                    action: Some(action.clone()),
                    ..Candidate4::default()
                })
                .collect(),
            pairs: Vec::new(),
            pair_objects: Vec::new(),
        }
    }

    #[test]
    fn only_distinct_single_choices_receive_labels() {
        let pending = Pending::Priority {
            player: SEAT,
            legal: Box::default(),
        };
        let source = ObjectId::new(1, 0);
        let pass = PlayerAction::PassPriority;
        let cast = PlayerAction::CastSpell {
            card: ObjectId::new(2, 0),
        };
        let tap = PlayerAction::ActivateManaAbility { source };
        let indexed = PlayerAction::ActivateAbility {
            source,
            ability_index: 0,
        };
        let mut menu = menu(
            &pending,
            &[pass.clone(), cast.clone(), tap.clone(), indexed.clone()],
        );
        assert!(super::exact_tap(&menu, 2, &tap));
        assert!(!super::exact_tap(&menu, 3, &tap));
        assert!(!super::exact_tap(&menu, 3, &indexed));
        menu.candidates[2].group_object_ids = vec![source, ObjectId::new(4, 0)];
        assert!(!super::exact_tap(&menu, 2, &tap));
        menu.candidates[2].group_object_ids.clear();
        assert_eq!(choice_indices(&menu, &pending, &cast, &pass), Ok((1, 0)));
        assert_eq!(choice_indices(&menu, &pending, &indexed, &pass), Ok((3, 0)));
        assert_eq!(
            choice_indices(&menu, &pending, &tap, &indexed),
            Err("mana_shortcut_alias")
        );
        assert_eq!(
            choice_indices(&menu, &pending, &tap, &PlayerAction::CancelCast),
            Err("unrepresented_rejected")
        );
        menu.head = HeadKind4::SubsetPick;
        assert_eq!(
            choice_indices(&menu, &pending, &cast, &pass),
            Err("not_single_choice")
        );
        menu.head = HeadKind4::SingleChoice;
        menu.candidates.truncate(1);
        assert_eq!(
            choice_indices(&menu, &pending, &cast, &pass),
            Err("no_group_choice")
        );
    }

    #[test]
    fn aliases_of_one_target_group_are_never_opposed() {
        let a = ObjectId::new(1, 0);
        let b = ObjectId::new(2, 0);
        let pending = Pending::ChooseTargets {
            player: SEAT,
            options: vec![a, b],
            player_options: vec![SEAT],
            min: 1,
            max: 1,
            reason: Default::default(),
        };
        let object = PlayerAction::ChooseTargets {
            objects: vec![a],
            players: vec![],
        };
        let member = PlayerAction::ChooseObjects { objects: vec![b] };
        let player = PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![SEAT],
        };
        let mut menu = menu(&pending, &[object.clone(), player.clone()]);
        menu.candidates[0].group_object_ids = vec![a, b];
        assert_eq!(
            choice_indices(&menu, &pending, &player, &member),
            Ok((1, 0))
        );
        assert_eq!(
            choice_indices(&menu, &pending, &object, &member),
            Err("same_candidate")
        );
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
        let mut choice = args;
        choice[5] = "--choice-pairs";
        assert!(
            Args::try_parse_from(args[..5].iter().copied().chain(["--verify-mana-waste"])).is_err()
        );
        assert!(Args::try_parse_from(args.into_iter().chain(["--verify-mana-waste"])).is_err());
        assert!(Args::try_parse_from(choice.into_iter().chain(["--verify-mana-waste"])).is_ok());
        assert!(Args::try_parse_from(choice).is_ok());
        for flag in [
            "--authored",
            "--traces",
            "--depths=3",
            "--calendar=file",
            "--timing-pairs=file",
        ] {
            assert!(Args::try_parse_from(choice.into_iter().chain([flag])).is_err());
        }
    }
}
