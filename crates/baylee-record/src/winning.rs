//! Recover a local puzzle player's accepted actions for independent replay.

use super::{GamePreset, Line, PlayerAction, RECORD_VERSION, Source, lines_of};

/// Return only the winning player's own inputs, including automation settings,
/// from a complete local record of this preset. House answers are regenerated
/// during replay. A rejected click has no input line. This extracts a candidate
/// solution, never proof of a win.
#[must_use]
pub fn winning_inputs(
    record: &[u8],
    expected: &GamePreset,
    player: u8,
    limit: usize,
) -> Option<Vec<PlayerAction>> {
    if !record.ends_with(b"\n") {
        return None;
    }
    let mut lines = lines_of(record);
    let Line::Header {
        record: RECORD_VERSION,
        preset,
        ..
    } = lines.next()?.ok()?
    else {
        return None;
    };
    if *preset != *expected {
        return None;
    }
    let mut actions = Vec::new();
    let mut lines = lines.enumerate();
    while let Some((index, line)) = lines.next() {
        let line = line.ok()?;
        let n = match &line {
            Line::Header { .. } => return None,
            Line::Input { n, .. }
            | Line::Chair { n, .. }
            | Line::Connection { n, .. }
            | Line::Setting { n, .. }
            | Line::DeclaredMind { n, .. }
            | Line::End { n, .. } => *n,
        };
        if n != index as u64 {
            return None;
        }
        match line {
            Line::Input {
                seat, by, action, ..
            } if seat == player => {
                if by != Source::Seat || actions.len() == limit {
                    return None;
                }
                actions.push(action);
            }
            Line::End { winners, .. } => {
                return (winners == [player] && lines.next().is_none()).then_some(actions);
            }
            _ => {}
        }
    }
    None
}
