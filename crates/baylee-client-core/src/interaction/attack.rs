//! Explicit, reversible controls for the attack declaration being drafted,
//! and the one rule every way of choosing a defender goes through.
use super::{Defender, Interaction, Mode, ObjectId, Pending};

/// A local edit. None of these sends the declaration to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackOption {
    /// Aim subsequent declarations at this defender.
    Aim(Defender),
    /// Send only creatures that have not already been assigned.
    AddRemaining,
    /// Withdraw every attacker without changing the aim.
    WithdrawAll,
    /// Withdraw an assigned creature, or send an unassigned one at the aim.
    Toggle(ObjectId),
}

/// The creatures a player sent before saying where: the next defender
/// chosen takes them (a five-seat Commander game, 15.12.2026).
///
/// A declaration starts aimed at the engine's first defender, and at a
/// table of several opponents that is whoever sits first in seat order,
/// not a choice. Players pressed their creature and then the planeswalker
/// or the player it was meant for; the press only moved the aim, and every
/// such attack went to the same seat. Two creatures pressed in turn with a
/// defender after each went one defender late each.
///
/// So a creature sent at an aim the player did not choose leads, and the
/// next defender chosen, by any door (a planeswalker or a battle on the
/// table, a seat's plate or tab, the list's row, the aim key), takes the
/// lead there. Aiming first works as it always did: a defender chosen with
/// no lead standing is the aim, and creatures sent at it lead nothing. A
/// creature a defender took is placed and leaves the lead, so a defender
/// chosen next, before any new creature, is such an aim and moves nothing
/// already sent (review of 16.12.2026: a second defender used to carry the
/// placed creature along, so aiming the next creature at another seat took
/// the first one's attack away unannounced). Pressing a placed creature
/// again, where the aim now is, moves it (report 24's re-press). The next
/// creature sent starts a new lead.
///
/// The aim key is the one door that cannot point at a defender directly:
/// it walks there a step at a time. So a run of its steps is one choice and
/// carries what its first step took to wherever the walk stops (else a
/// creature walked toward the fifth defender stayed at the second while the
/// aim named the fifth). A press on a defender, or a creature sent or
/// withdrawn, ends the run.
///
/// One player to attack is a choice already made, so a duel's declaration
/// never leads, planeswalkers or not (report 24's re-press stays its way
/// of moving a creature there).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lead {
    /// Sent at an aim nobody chose and not placed yet, in the order they
    /// were sent: what the rules kept from the last defender chosen stays.
    creatures: Vec<ObjectId>,
    /// What the aim key's run of steps carries: placed by its first step,
    /// moved on by each next one.
    walked: Vec<ObjectId>,
    /// The last defender chosen took a lead, so a creature sent now starts
    /// a new one.
    placed: bool,
    /// The aim is the player's and took no lead: creatures sent now go
    /// there and lead nothing.
    chosen: bool,
}

impl Lead {
    /// How a declaration offering `defenders` starts: its first aim is a
    /// choice only where there is one player to attack.
    pub(super) fn opening(defenders: &[Defender]) -> Self {
        Self {
            chosen: defenders
                .iter()
                .filter(|d| matches!(d, Defender::Player(_)))
                .count()
                <= 1,
            ..Self::default()
        }
    }

    /// `id` was sent at the aim, or moved there by a press.
    pub(super) fn sent(&mut self, id: ObjectId) {
        self.walked.clear();
        if self.chosen {
            return;
        }
        if std::mem::take(&mut self.placed) {
            self.creatures.clear();
        }
        if !self.creatures.contains(&id) {
            self.creatures.push(id);
        }
    }

    /// `id` left the declaration, or was put somewhere on purpose.
    pub(super) fn withdrawn(&mut self, id: ObjectId) {
        self.creatures.retain(|c| *c != id);
        self.walked.clear();
    }

    /// Every attacker left the declaration.
    pub(super) fn clear(&mut self) {
        self.creatures.clear();
        self.walked.clear();
        self.placed = false;
    }
}

/// Points the declaration at `defenders[at]`, taking the lead with it.
///
/// The one door every defender choice goes through, so a tap, a row and a
/// key cannot come to mean different things. A lead creature the rules keep
/// from that defender (an [`AttackLimit`](baylee_engine::choice::AttackLimit))
/// stays where it was and stays in the lead; every other one is placed
/// there and leaves it, so the next defender chosen moves none of them.
pub(super) fn aim(
    pending: &Pending,
    defenders: &[Defender],
    pairs: &mut [(ObjectId, Defender)],
    focus: &mut usize,
    lead: &mut Lead,
    at: usize,
) -> bool {
    point(pending, defenders, pairs, focus, lead, at, false)
}

/// [`aim`], for a press (`walk` false) or a step of the aim key's walk,
/// which goes on carrying what its run of steps took ([`Lead`]).
fn point(
    pending: &Pending,
    defenders: &[Defender],
    pairs: &mut [(ObjectId, Defender)],
    focus: &mut usize,
    lead: &mut Lead,
    at: usize,
    walk: bool,
) -> bool {
    let Some(&defender) = defenders.get(at) else {
        return false;
    };
    *focus = at;
    let walked = std::mem::take(&mut lead.walked);
    let walked = if walk { walked } else { Vec::new() };
    if lead.creatures.is_empty() && walked.is_empty() {
        lead.chosen = true;
        return true;
    }
    let mut run = Vec::new();
    for (attacker, to) in pairs.iter_mut() {
        let waiting = lead.creatures.contains(attacker);
        let walking = walked.contains(attacker);
        if !waiting && !walking {
            continue;
        }
        if super::attacker_may_attack(pending, *attacker, defender) {
            *to = defender;
            lead.creatures.retain(|c| c != attacker);
            run.push(*attacker);
        } else if walking {
            // Kept from this one, it stays where the walk left it and goes
            // on with the walk.
            run.push(*attacker);
        }
    }
    if walk {
        lead.walked = run;
    }
    lead.placed = true;
    lead.chosen = false;
    true
}

impl Interaction {
    /// Stable option order while a declaration is edited: defenders, bulk
    /// controls, then the engine's candidates. Invalid or foreign prompts
    /// offer nothing.
    #[must_use]
    pub fn attack_options(&self) -> Vec<AttackOption> {
        if !self.is_mine() {
            return Vec::new();
        }
        let Mode::Attackers {
            candidates,
            defenders,
            ..
        } = &self.mode
        else {
            return Vec::new();
        };
        defenders
            .iter()
            .copied()
            .map(AttackOption::Aim)
            .chain([AttackOption::AddRemaining, AttackOption::WithdrawAll])
            .chain(candidates.iter().copied().map(AttackOption::Toggle))
            .collect()
    }

    /// Apply an option after revalidating it against the current prompt.
    /// Bulk addition preserves attacks already assigned to other defenders.
    pub fn edit_attack(&mut self, option: AttackOption) -> bool {
        self.edit(|i| i.apply_attack(option))
    }

    fn apply_attack(&mut self, option: AttackOption) -> bool {
        if !self.attack_options().contains(&option) {
            return false;
        }
        let pending = &self.pending;
        let Mode::Attackers {
            candidates,
            defenders,
            pairs,
            focus,
            lead,
        } = &mut self.mode
        else {
            return false;
        };
        match option {
            AttackOption::Aim(defender) => {
                let Some(at) = defenders.iter().position(|d| *d == defender) else {
                    return false;
                };
                aim(pending, defenders, pairs, focus, lead, at);
            }
            AttackOption::WithdrawAll => {
                pairs.clear();
                lead.clear();
            }
            AttackOption::AddRemaining => {
                let Some(defender) = defenders.get(*focus).copied() else {
                    return false;
                };
                for id in candidates {
                    if !pairs.iter().any(|(a, _)| a == id)
                        && super::attacker_may_attack(pending, *id, defender)
                    {
                        pairs.push((*id, defender));
                        lead.sent(*id);
                    }
                }
            }
            AttackOption::Toggle(id) => {
                if let Some(at) = pairs.iter().position(|(a, _)| *a == id) {
                    pairs.remove(at);
                    lead.withdrawn(id);
                } else if let Some(defender) = defenders.get(*focus).copied()
                    && super::attacker_may_attack(pending, id, defender)
                {
                    pairs.push((id, defender));
                    lead.sent(id);
                } else {
                    return false;
                }
            }
        }
        true
    }

    /// The aim key's walk, by `delta` defenders and wrapping: a defender
    /// chosen like any other, except that a run of steps is one choice, so
    /// what its first step took walks on with the aim ([`Lead`]).
    pub(super) fn walk_attack_aim(&mut self, delta: i32) {
        let pending = &self.pending;
        let Mode::Attackers {
            defenders,
            pairs,
            focus,
            lead,
            ..
        } = &mut self.mode
        else {
            return;
        };
        let Ok(len) = i64::try_from(defenders.len()) else {
            return;
        };
        if len == 0 {
            return;
        }
        let next = (i64::try_from(*focus).unwrap_or(0) + i64::from(delta)).rem_euclid(len);
        point(
            pending,
            defenders,
            pairs,
            focus,
            lead,
            usize::try_from(next).unwrap_or(0),
            true,
        );
    }
}
