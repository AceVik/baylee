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
    pub rollouts: usize,
    pub alternatives: usize,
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
                    let (end, last, taps) = chain(lines, index, *seat, &sources);
                    chain_until[usize::from(*seat)] = last;
                    stats.bump("chains");
                    match end {
                        ChainEnd::Cast(card) => {
                            stats.bump("chains_to_cast");
                            stats.bump(&format!("situations_by_{by:?}"));
                            let roll = rollouts_left > 0;
                            let rolled = situation::analyse(
                                &session,
                                &view,
                                &legal,
                                card,
                                &taps,
                                roll.then_some(options.alternatives),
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

/// The seat's chain of taps from `start`: how it ends, the index of its last
/// line, and the permanents tapped.
fn chain(
    lines: &[Line],
    start: usize,
    seat: u8,
    sources: &BTreeSet<ObjectId>,
) -> (ChainEnd, usize, BTreeSet<ObjectId>) {
    let mut taps = BTreeSet::new();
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
            PlayerAction::CastSpell { card } => return (ChainEnd::Cast(*card), index, taps),
            PlayerAction::PassPriority => return (ChainEnd::Pass, index, taps),
            PlayerAction::ChooseColor { .. } | PlayerAction::ChooseManaAbility { .. } => {}
            _ => match tapped(action) {
                Some(id) if sources.contains(&id) => {
                    taps.insert(id);
                }
                Some(_) => return (ChainEnd::Ability, index, taps),
                None => return (ChainEnd::Other, index, taps),
            },
        }
    }
    (ChainEnd::Open, lines.len(), taps)
}

fn check_hash(session: &Session, expected: &str) -> anyhow::Result<()> {
    let actual = format!("{:016x}", session.snapshot_hash());
    ensure!(expected == actual, "snapshot mismatch");
    Ok(())
}
