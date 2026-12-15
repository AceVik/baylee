//! Hash-checked replay that stops at every payment situation.
use std::collections::BTreeSet;

use anyhow::{Context as _, ensure};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::{Session, record::Line};

use super::situation;
use super::stats::Stats;

#[derive(Clone, Copy)]
pub(super) struct Options {
    pub resolve: Option<baylee_train::mana4::Answers>,
    /// The format byte rows carry instead of the record's preset (`planned_format`).
    pub format: Option<u8>,
    /// Spells cast from outside the hand are read too (v3 rows).
    pub outside: bool,
    pub emit: bool,
    pub rollouts: usize,
    pub alternatives: usize,
    pub worlds: usize,
}

/// How a chain of mana taps ended.
enum ChainEnd {
    Cast(ObjectId),
    Ability,
    Pass,
    Other,
    Open,
}

pub(super) fn game(lines: &[Line], options: Options, stats: &mut Stats) -> anyhow::Result<()> {
    let Some(Line::Header {
        preset,
        hash,
        record,
        ..
    }) = lines.first()
    else {
        anyhow::bail!("record has no header");
    };
    ensure!(
        *record == baylee_gamehost::record::RECORD_VERSION,
        "unsupported record version"
    );
    let mut session = Session::new(preset).context("session could not be built")?;
    check_hash(&session, hash)?;
    for seat in 0..preset.seats.len() {
        session.take_over(PlayerId::new(u8::try_from(seat)?));
    }
    stats.bump(&format!("games_seats_{}", preset.seats.len()));
    stats.format = options.format.unwrap_or(preset.format as u8);
    let mut chain_until = [0_usize; 8];
    let mut rollouts_left = options.rollouts;
    for (index, line) in lines.iter().enumerate().skip(1) {
        let Line::Input {
            n,
            at,
            seat,
            by,
            action,
            hash,
            ..
        } = line
        else {
            continue;
        };
        ensure!(usize::from(*seat) < chain_until.len(), "invalid seat");
        let player = PlayerId::new(*seat);
        let in_chain = index <= chain_until[usize::from(*seat)];
        if matches!(action, PlayerAction::CastSpell { .. }) {
            stats.bump("casts");
            if !in_chain {
                stats.bump("casts_without_taps");
            }
        }
        if !in_chain
            && may_tap(action)
            && let Some((Pending::Priority { legal, .. }, view)) =
                session.view_for_with_context(player)
        {
            {
                let sources = situation::source_ids(&view, &legal);
                if tapped(action).is_some_and(|id| sources.contains(&id)) {
                    let (end, last) = chain(lines, index, *seat, &sources);
                    chain_until[usize::from(*seat)] = last;
                    stats.bump("chains");
                    match end {
                        ChainEnd::Cast(card) => {
                            stats.bump("chains_to_cast");
                            stats.bump(&format!("situations_by_{by:?}"));
                            stats.at = (*n, *seat);
                            let roll = rollouts_left > 0;
                            let rolled = situation::analyse(
                                &session,
                                &view,
                                &legal,
                                card,
                                roll.then_some((options.alternatives, options.worlds)),
                                stats,
                            );
                            if rolled {
                                rollouts_left -= 1;
                            }
                        }
                        ChainEnd::Ability => stats.bump("chains_to_ability"),
                        ChainEnd::Pass => stats.bump("chains_to_pass"),
                        ChainEnd::Other => stats.bump("chains_to_other"),
                        ChainEnd::Open => stats.bump("chains_open"),
                    }
                }
            }
        }
        session.tell_time(*at);
        session
            .act_slice(player, action.clone(), 0)
            .map_err(|error| anyhow::anyhow!("input {n} refused: {error}"))?;
        check_hash(&session, hash).with_context(|| format!("after input {n}"))?;
    }
    Ok(())
}

const fn may_tap(action: &PlayerAction) -> bool {
    matches!(
        action,
        PlayerAction::ActivateManaAbility { .. } | PlayerAction::ActivateAbility { .. }
    )
}

const fn tapped(action: &PlayerAction) -> Option<ObjectId> {
    match action {
        PlayerAction::ActivateManaAbility { source }
        | PlayerAction::ActivateAbility { source, .. } => Some(*source),
        _ => None,
    }
}

/// The seat's chain of taps from `start`: how it ends, the index of its
/// last line.
fn chain(
    lines: &[Line],
    start: usize,
    seat: u8,
    sources: &BTreeSet<ObjectId>,
) -> (ChainEnd, usize) {
    for (index, line) in lines.iter().enumerate().skip(start) {
        let Line::Input {
            seat: by, action, ..
        } = line
        else {
            continue;
        };
        if *by != seat || action.is_automation_setting() {
            continue;
        }
        match action {
            PlayerAction::CastSpell { card } => return (ChainEnd::Cast(*card), index),
            PlayerAction::PassPriority => return (ChainEnd::Pass, index),
            PlayerAction::ChooseColor { .. } | PlayerAction::ChooseManaAbility { .. } => {}
            _ => match tapped(action) {
                Some(id) if sources.contains(&id) => {}
                Some(_) => return (ChainEnd::Ability, index),
                None => return (ChainEnd::Other, index),
            },
        }
    }
    (ChainEnd::Open, lines.len())
}

fn check_hash(session: &Session, expected: &str) -> anyhow::Result<()> {
    let actual = format!("{:016x}", session.snapshot_hash());
    ensure!(expected == actual, "snapshot mismatch");
    Ok(())
}

/// The format byte the client sends at runtime for a set of games, by the
/// shape the set was planned as (#609): the records of `a-hl2` and `h-hl2-*`
/// say `Freeform`, but a Highlander table reaches the net as
/// `FormatId::Highlander` (`OpeningFormat::of_key`). Commander is 0 and
/// Standard plays Freeform (2). `None` for a set whose name states no shape;
/// its rows then keep the record's own format.
pub(super) fn planned_format(set: &str) -> Option<u8> {
    use baylee_core::preset::FormatId;
    let shape = set.split_once('-').map_or(set, |(_, rest)| rest);
    let shape = shape.split('-').next().unwrap_or(shape);
    let id = if shape.starts_with("hl") {
        FormatId::Highlander
    } else if shape.starts_with("cmd") {
        FormatId::Commander
    } else if shape.starts_with("std") {
        FormatId::Freeform
    } else {
        return None;
    };
    Some(id as u8)
}

#[cfg(test)]
mod tests {
    use super::planned_format;

    #[test]
    fn a_set_name_gives_the_format_the_client_sends() {
        for (set, byte) in [
            ("a-cmd2", 0),
            ("a-cmd3", 0),
            ("h-cmd4-r07", 0),
            ("a-hl2", 1),
            ("h-hl2-r00", 1),
            ("a-std2", 2),
            ("h-std2-r29", 2),
        ] {
            assert_eq!(planned_format(set), Some(byte), "{set}");
        }
        assert_eq!(planned_format("scratch"), None);
        assert_eq!(planned_format("a-xyz"), None);
    }
}
