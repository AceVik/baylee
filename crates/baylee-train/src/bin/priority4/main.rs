//! Fit and shadow a cheap priority policy on two disjoint eval4 runs.
//! No action is sent to a game. The recurrent seat sees every observation.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use anyhow::{Result, ensure};
use baylee_cards_pool as _;
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_train_ops::files::atomic_json;
use baylee_view::PlayerView;
use clap::Parser;
use serde::Serialize;
use serde_json::json;

mod policy;
mod replay;
use policy::{Plan, Policy, Question, interrupt, question};

#[derive(Parser)]
struct Args {
    /// Training games with measured search and full distillation labels.
    #[arg(long)]
    fit: PathBuf,
    /// Separate development games. The fit is frozen before reading them.
    #[arg(long)]
    dev: PathBuf,
    /// Fresh local JSON file for the fitted table and shadow measurements.
    #[arg(long)]
    out: PathBuf,
}

#[derive(Default, Serialize)]
struct Stats {
    frames: usize,
    neural_choices: usize,
    stack_choices: usize,
    stack_passes: usize,
    guarded: usize,
    response_available: usize,
    mana_only: usize,
    max_stack_depth: usize,
    may_choices: usize,
    pass_stack: usize,
    pass_to_mark: usize,
    continued: usize,
    repeated_yes: usize,
    repeated_no: usize,
    interrupted: usize,
    proposals: usize,
    disagreements: usize,
}

#[derive(Default)]
struct Seat {
    turn: Option<u32>,
    plan: Option<Plan>,
    // An interrupted order must actually return control. Do not start
    // a new one on the very question that was meant to wake the net.
    wake: bool,
    remembered: BTreeMap<AbilityRef, bool>,
}

impl Seat {
    fn observe(&mut self, view: &PlayerView) {
        let changed = self.turn.replace(view.turn).is_some_and(|t| t != view.turn);
        if changed || interrupt(view) {
            self.remembered.clear();
        }
        if let Some(plan) = &mut self.plan
            && (changed || interrupt(view) || !plan.advance(view.stack.iter().map(|o| o.id)))
        {
            self.plan = None;
            self.wake = true;
        }
    }

    fn propose(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        model: &Policy,
        stats: &mut Stats,
    ) -> Option<PlayerAction> {
        if std::mem::take(&mut self.wake) {
            stats.interrupted += 1;
            return None;
        }
        let plan = self.plan.take();
        let key = question(view, pending)?;
        let answer = model.predict(key)?;
        match (pending, key, &answer) {
            (
                Pending::Priority { legal, .. },
                Question::Stack { .. },
                PlayerAction::PassPriority,
            ) => {
                if plan.is_some() {
                    self.plan = plan;
                    stats.continued += 1;
                } else {
                    let new = model.plan(view, legal)?;
                    if new.mark.is_some() {
                        stats.pass_to_mark += 1;
                    } else {
                        stats.pass_stack += 1;
                    }
                    self.plan = Some(new);
                }
            }
            (_, Question::May { ability, .. }, PlayerAction::YesNo(value)) => {
                if self.remembered.get(&ability) != Some(value) {
                    return None;
                }
                if *value {
                    stats.repeated_yes += 1;
                } else {
                    stats.repeated_no += 1;
                }
            }
            _ => return None,
        }
        Some(answer)
    }

    fn compare(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        action: &PlayerAction,
        model: &Policy,
        stats: &mut Stats,
    ) {
        stats.neural_choices += 1;
        if matches!(pending, Pending::Priority { .. }) && !view.stack.is_empty() {
            stats.stack_choices += 1;
            stats.stack_passes += usize::from(*action == PlayerAction::PassPriority);
            match question(view, pending) {
                Some(Question::Stack {
                    with_response: Some(_),
                    ..
                }) => stats.response_available += 1,
                Some(Question::Stack {
                    with_response: None,
                    ..
                }) => stats.mana_only += 1,
                _ => stats.guarded += 1,
            }
        }
        if let Some(proposed) = self.propose(view, pending, model, stats) {
            stats.proposals += 1;
            if proposed != *action {
                stats.disagreements += 1;
                self.plan = None;
            }
        }
        // Only the *next* question can borrow this answer.
        if let (Some(Question::May { ability, .. }), PlayerAction::YesNo(value)) =
            (question(view, pending), action)
        {
            stats.may_choices += 1;
            self.remembered.insert(ability, *value);
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(!args.out.exists(), "use a fresh report path");
    let mut policy = Policy::default();
    let fit = replay::visit(&args.fit, |seed, view, choice| {
        if let Some((pending, action, true)) = choice
            && let Some(key) = question(view, pending)
        {
            policy.teach(seed, key, action);
        }
    })?;
    let training: BTreeSet<_> = fit.seeds.iter().copied().collect();
    let mut stats = Stats::default();
    let mut seats = BTreeMap::new();
    let dev = replay::visit(&args.dev, |seed, view, choice| {
        let seat = seats.entry((seed, view.seat)).or_insert_with(Seat::default);
        stats.frames += 1;
        stats.max_stack_depth = stats.max_stack_depth.max(view.stack.len());
        seat.observe(view);
        if let Some((pending, action, true)) = choice {
            seat.compare(view, pending, action, &policy, &mut stats);
        }
    })?;
    ensure!(
        dev.seeds.iter().all(|seed| !training.contains(seed)),
        "shared fit/dev seed"
    );
    ensure!(
        fit.model == dev.model && fit.thinking_steps == dev.thinking_steps,
        "expected the same frozen policy at the same depth in fit and dev"
    );
    let table = policy.0.iter().map(|(key, evidence)| {
        json!({"question":key, "evidence":evidence, "prediction":policy.predict(*key)})
    }).collect::<Vec<_>>();
    let report = json!({"mode":"offline_shadow", "fit_run":fit, "dev_run":dev,
        "dev":stats,"table":table});
    atomic_json(&args.out, &report)?;
    println!("{}", serde_json::to_string_pretty(&stats)?);
    Ok(())
}
