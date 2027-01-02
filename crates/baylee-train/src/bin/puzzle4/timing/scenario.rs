//! A separate intake for versioned openings. Check the entire batch before
//! starting even the first session, and all first questions before loading G3.

use super::{Mode, Pair, Prepared, Puzzle, Start, divergence, opening::Pins, read_actions};
use anyhow::{Context as _, Result, ensure};
use baylee_engine::choice::PlayerAction;
use baylee_train::authored::scenario::{self, Prepared as Position};
use baylee_train_ops::opening_pins::scenario::{Object, ScenarioBinding};
use std::collections::BTreeSet;
use std::path::Path;

#[cfg(test)]
mod tests;

struct Bound {
    pair: Pair,
    pins: ScenarioBinding,
    position: Position,
    win: PlayerAction,
    loss: PlayerAction,
}

fn read_static(input: &Path, path: &Path) -> Result<Vec<Bound>> {
    let base = input.parent().context("no manifest directory")?;
    let pairs: Vec<Object<Pair>> = serde_json::from_slice(&std::fs::read(input)?)?;
    let bindings: Vec<ScenarioBinding> = serde_json::from_slice(&std::fs::read(path)?)?;
    ensure!(
        !pairs.is_empty() && bindings.len() == pairs.len(),
        "one binding per scenario required"
    );
    let mut seen = BTreeSet::new();
    let mut splits = BTreeSet::new();
    let mut starts = Vec::with_capacity(pairs.len());
    for (Object(pair), pins) in pairs.into_iter().zip(bindings) {
        ensure!(pins.opening.split == pair.split, "scenario split changed");
        ensure!(
            pair.additional_losses.is_empty(),
            "unbound additional losses"
        );
        let bytes = std::fs::read(base.join(&pair.position))?;
        let position = scenario::parse_for_export(&bytes, &pins)?;
        ensure!(
            seen.insert(position.identity().preset_sha256.clone()),
            "duplicate position"
        );
        splits.insert(pair.split.clone());
        starts.push((pair, pins, position));
    }
    ensure!(splits.len() == 2, "need scenarios in fit and dev");

    // Retain only the first commands. The common replay reader rechecks both
    // file digests before using any continuation and verifies the outcomes.
    let mut rows = Vec::with_capacity(starts.len());
    for (pair, pins, position) in starts {
        let win = read_actions(
            &base.join(&pair.win),
            Mode::Choice,
            Some(&pins.opening.win_sha256),
        )?;
        let loss = read_actions(
            &base.join(&pair.loss),
            Mode::Choice,
            Some(&pins.opening.loss_sha256),
        )?;
        ensure!(
            divergence(&win, &loss, Mode::Choice)? == 0
                && (win[0] == PlayerAction::PassPriority || loss[0] == PlayerAction::PassPriority),
            "expected pass against an alternative at the first priority"
        );
        rows.push(Bound {
            pair,
            pins,
            position,
            win: win[0].clone(),
            loss: loss[0].clone(),
        });
    }
    Ok(rows)
}

pub(crate) fn prepare_scenarios<'a>(input: &'a Path, path: &Path) -> Result<Prepared<'a>> {
    let rows = read_static(input, path)?;
    let mut starts = Vec::with_capacity(rows.len());
    for Bound {
        pair,
        pins,
        position,
        win,
        loss,
    } in rows
    {
        position.first_priority()?.verify(&pins, &win, &loss)?;
        let (name, preset, identity) = position.into_parts();
        let digest = identity.position_sha256;
        let puzzle = Puzzle::Position {
            name,
            digest: digest.clone(),
            preset: Box::new(preset),
        };
        starts.push(Start {
            pair,
            digest,
            puzzle,
            opening: Some(Pins::Scenario(pins)),
        });
    }
    Ok(Prepared {
        base: input.parent().context("no manifest directory")?,
        starts,
    })
}
