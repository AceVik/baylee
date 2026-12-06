//! A critic's conversion of a record that diverges from this build's engine
//! (`convert4 --value-only --value-prefix-on-divergence`).
//!
//! A record whose replay audit reports `Diverged` at input `k` is exact up to
//! the state before that input: every hash before it matched. The game's
//! recorded result is still the true outcome of the positions on that exact
//! prefix, so a value critic can learn from them. [`cut_at`] cuts the record
//! before input `k` (and drops its `end` line), and the conversion replays
//! that prefix, which is held to its hashes exactly like any record. No frame
//! after the divergence is ever made.
//!
//! What a cut record cannot give: the engine's final state past the
//! divergence. Its outcome is read from the record's `end` line (the winners;
//! a team's eliminated-ally penalty, which needs the survivors, is not
//! applied, and a draw, whose share needs them, is refused), and the
//! auxiliary targets that read the final state (life totals, turns left) are
//! not meaningful; only the outcome is.

use baylee_gamehost::record::Line;

/// What was cut off a record: for its ready marker (`value_prefix`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueCut {
    /// Decision inputs (the inputs that are no client setting) before the divergence.
    pub kept_decisions: u64,
    /// Decision inputs of the whole record.
    pub total_decisions: u64,
    /// The replay audit's reason for the cut.
    pub reason: String,
}

/// A record cut before its first diverging input.
pub(super) struct Cut {
    /// The record up to, not including, the diverging input.
    pub prefix: Vec<u8>,
    pub cut: ValueCut,
    /// The recorded winners.
    pub winners: Vec<u8>,
    /// The turn the game ended in.
    pub turn: u32,
    pub teams: Vec<Option<u8>>,
}

/// The decision inputs of a record: its `input` lines but the client
/// settings (hold, yield and policy toggles). Lines that do not parse count
/// nothing.
#[must_use]
pub fn decision_inputs(record: &[u8]) -> u64 {
    lines(record)
        .filter_map(|line| serde_json::from_slice::<Line>(line).ok())
        .filter(|line| is_decision(line))
        .count() as u64
}

fn is_decision(line: &Line) -> bool {
    matches!(line, Line::Input { action, .. } if !action.is_automation_setting())
}

fn lines(record: &[u8]) -> impl Iterator<Item = &[u8]> {
    record.split(|&b| b == b'\n').filter(|l| !l.is_empty())
}

/// Cuts `record` before its input `diverged_at`.
///
/// # Errors
/// A record without a header, an `end` line or the input it diverged at, or
/// one that ended in a draw.
pub(super) fn cut_at(record: &[u8], diverged_at: u64, reason: &str) -> Result<Cut, String> {
    let mut prefix = Vec::new();
    let mut cut_found = false;
    let (mut kept, mut total) = (0, 0);
    let mut teams = None;
    let mut end = None;
    for line in lines(record) {
        let parsed = serde_json::from_slice::<Line>(line).map_err(|e| e.to_string())?;
        match &parsed {
            Line::Header { preset, .. } => {
                teams = Some(preset.seats.iter().map(|s| s.team).collect::<Vec<_>>());
            }
            Line::End { winners, turn, .. } => end = Some((winners.clone(), *turn)),
            Line::Input { n, .. } if *n == diverged_at => cut_found = true,
            _ => {}
        }
        if is_decision(&parsed) {
            total += 1;
            kept += u64::from(!cut_found);
        }
        if !cut_found && !matches!(parsed, Line::End { .. }) {
            prefix.extend_from_slice(line);
            prefix.push(b'\n');
        }
    }
    let teams = teams.ok_or("first line is not a header")?;
    if !cut_found {
        return Err(format!("no input {diverged_at} to cut the record at"));
    }
    let (winners, turn) = end.ok_or("a cut record has no end line: its outcome is unknown")?;
    if winners.is_empty() {
        return Err(
            "a cut record is a draw: its share needs the survivors the replay cannot reach".into(),
        );
    }
    Ok(Cut {
        prefix,
        cut: ValueCut {
            kept_decisions: kept,
            total_decisions: total,
            reason: reason.to_owned(),
        },
        winners,
        turn: turn.unwrap_or(0),
        teams,
    })
}
