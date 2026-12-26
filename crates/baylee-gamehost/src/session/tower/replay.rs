use super::budget::Limits;
use super::{
    AIProfile, Checker, FormatId, GamePreset, Instant, Line, MAX_LINE_BYTES, MAX_RECORD_BYTES,
    MAX_RECORD_LINES, Pending, PlayerId, Refused, SeatController, Session,
};
use crate::record::ConnectionChange;
use crate::session::SessionRegistry;
use baylee_engine::engine::LoopDetection;

pub(super) fn preflight(
    preset: &GamePreset,
    bytes: &[u8],
    deadline: Instant,
) -> Result<(), Refused> {
    if Instant::now() >= deadline {
        return Err(Refused::Budget);
    }
    if bytes.is_empty() || bytes.len() > MAX_RECORD_BYTES {
        return Err(Refused::Budget);
    }
    if !bytes.ends_with(b"\n")
        || !valid_preset(preset)
        || preset.seats[1].controller != SeatController::Ai(AIProfile::TOWER_EXPERT)
    {
        return Err(Refused::Invalid);
    }
    for (n, line) in bytes[..bytes.len() - 1]
        .split(|byte| *byte == b'\n')
        .enumerate()
    {
        if n >= MAX_RECORD_LINES || line.len() > MAX_LINE_BYTES {
            return Err(Refused::Budget);
        }
        if line.is_empty() {
            return Err(Refused::Invalid);
        }
    }
    Ok(())
}

pub(super) fn valid_preset(preset: &GamePreset) -> bool {
    preset.format == FormatId::Custom
        && preset.validate().is_ok()
        && super::super::challenge::valid(preset)
        && preset.house_rules.challenge_policy_seed.is_some()
        && preset.seats[0].controller == SeatController::Open
        && matches!(preset.seats[1].controller, SeatController::Ai(_))
        && preset
            .seats
            .iter()
            .all(|seat| seat.capabilities == baylee_core::preset::SeatCapabilities::default())
}

pub(super) fn apply<D: LoopDetection, R: SessionRegistry>(
    session: &mut Session<D, R>,
    checker: &mut Checker,
    line: Line,
    next: u64,
    ended: &mut bool,
    limits: Limits,
) -> Result<u64, Refused> {
    match line {
        Line::Input {
            n,
            at,
            seat,
            by,
            action,
            hash,
            seen,
            sealed,
        } if n == next => {
            if matches!(session.engine.pending(), Pending::GameOver(_)) {
                return Err(Refused::Invalid);
            }
            let setting = action.is_automation_setting();
            if setting
                && session
                    .settings_made
                    .get(usize::from(seat))
                    .is_none_or(|made| *made >= session.settings_allowed())
            {
                return Err(Refused::Invalid);
            }
            session.seal_as_recorded(sealed);
            session.tell_time(at);
            if !session.replayed(PlayerId::new(seat), by, action) {
                return Err(Refused::Invalid);
            }
            if setting {
                session.settings_made[usize::from(seat)] += 1;
            }
            checker
                .check(&session.engine, Some(n), hash, seen.as_deref())
                .map_err(|_| Refused::Invalid)?;
            Ok(at)
        }
        // A seat's self-description never changes the policy or the result.
        Line::DeclaredMind {
            n,
            at,
            seat: 0,
            mind,
        } if n == next => {
            super::metadata::declaration(session, mind)?;
            Ok(at)
        }
        Line::Connection {
            n,
            at,
            seat: 0,
            change,
            sealed,
        } if n == next => apply_connection(session, at, change, sealed),
        Line::End {
            n,
            at,
            winners,
            reason,
            turn,
            // Counts for statistics, which decide nothing here.
            acts: _,
        } if n == next => {
            let Pending::GameOver(result) = session.engine.pending() else {
                return Err(Refused::Invalid);
            };
            let actual: Vec<u8> = session
                .winning_seats(*result)
                .iter()
                .map(|seat| seat.get())
                .collect();
            if winners != actual
                || reason != format!("{:?}", result.reason)
                || turn != Some(session.engine.state().turn.number)
                || limits.turns.is_some_and(|(min, max)| {
                    !(min..=max).contains(&session.engine.state().turn.number)
                })
            {
                return Err(Refused::Invalid);
            }
            *ended = true;
            Ok(at)
        }
        _ => Err(Refused::Invalid),
    }
}

/// Leaving/disconnecting and rejoining a solo Tower table pauses and resumes
/// without changing the rules state or Expert policy; replaying the log note
/// keeps live recovery's log folding and lost-seat state aligned.
fn apply_connection<D: LoopDetection, R: SessionRegistry>(
    session: &mut Session<D, R>,
    at: u64,
    change: ConnectionChange,
    sealed: Option<u32>,
) -> Result<u64, Refused> {
    if matches!(session.engine.pending(), Pending::GameOver(_)) {
        return Err(Refused::Invalid);
    }
    let lost = !session.lost_seats().is_empty();
    session.seal_as_recorded(sealed);
    session.tell_time(at);
    match change {
        ConnectionChange::Lost { wait_secs: None } if !lost => {
            if !session.connection_lost(PlayerId::new(0), None) {
                return Err(Refused::Invalid);
            }
        }
        ConnectionChange::Back if lost => {
            session.connection_back(PlayerId::new(0));
        }
        ConnectionChange::Lost { .. } | ConnectionChange::Back => {
            return Err(Refused::Invalid);
        }
    }
    Ok(at)
}
