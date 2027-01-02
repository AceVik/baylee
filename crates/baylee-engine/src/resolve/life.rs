//! Life totals and damage: gain/lose life, damage to players, objects,
//! and planeswalkers (loyalty removal).

#[allow(clippy::wildcard_imports)] // family modules share the resolve vocabulary
use super::*;
use crate::damage::{Assignment, DamageWork};
use crate::prevention::{Shield, ShieldKind, ShieldOrigin, Shielded};
use baylee_cards_dsl::Filter;
use baylee_core::types::TypeSet;

mod aimed;
mod attached_shield;
pub(super) mod batch57;
#[cfg(test)]
mod damage_pair_tests;
mod divided;
pub(super) mod ice_combat;

/// CR 810.9d: setting both heads' life totals affects just one head,
/// chosen by that team. Collect every choice before applying any change.
pub(super) fn set_totals(
    state: &mut GameState,
    res: &mut Resolution,
    changes: Vec<(PlayerId, i32)>,
) -> Option<Pending> {
    if state.two_headed_giant() {
        for &(player, _) in &changes {
            if let Some(other) = state.other_head(player)
                && changes.iter().any(|&(head, _)| head == other)
            {
                res.awaiting = Some(AwaitingOp::SetTeamLife(changes));
                return Some(Pending::ChoosePlayer {
                    player,
                    options: vec![player, other],
                });
            }
        }
    }
    for (player, change) in changes {
        state.change_life(player, change, Cause::Effect);
    }
    None
}

/// A life total another one is set to, which may be below zero (CR 107.1b
/// makes the exception); `None` for every other amount.
fn life_of(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    res: &Resolution,
    player: PlayerId,
) -> Option<i32> {
    match *amount {
        Amount::LifeTotal(PlayerRel::Recipient) => {
            Some(state.players[usize::from(player.get())].life)
        }
        Amount::LifeTotal(who) => super::players_of(who, state, you, res)
            .first()
            .map(|p| state.players[usize::from(p.get())].life),
        _ => None,
    }
}

/// Executes one life/damage effect.
#[allow(clippy::too_many_lines)] // the family is one flat table
pub(super) fn exec(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    let you = res.controller;
    match op {
        Effect::SacrificeEventDealDamageToEachBlocker { amount } => {
            sacrifice_blocked_event(state, res, &amount)
        }
        Effect::DealDamageEvenly { .. }
        | Effect::DealDamageWithCappedLifeGain { .. }
        | Effect::DealDamageWithLimitedLifeGain { .. }
        | Effect::DealDamage { .. }
        | Effect::GrantorDealsDamage { .. }
        | Effect::DealDamageWithoutPreventionOrRedirection { .. }
        | Effect::DealDamageWithoutPrevention { .. }
        | Effect::DealDamageToBothTargetInstances { .. }
        | Effect::DamagePermanentAndController { .. }
        | Effect::DealDamageToAttackedBy { .. }
        | Effect::DealDamageExcessToController { .. }
        | Effect::DealDamageToMatchingTargets { .. }
        | Effect::DealDamageToAttached { .. }
        | Effect::DealDamageDivided { .. }
        | Effect::Fight { .. }
        | Effect::DamageEqualToPower { .. }
        | Effect::EventObjectDealsDamageEqualToPower { .. }
        | Effect::EventObjectDealsDamage { .. }
        | Effect::EventObjectDealsDamageEach { .. }
        | Effect::DealDamageEvenlyToFilter { .. }
        | Effect::TargetDealsDamageToController { .. }
        | Effect::DealDamageToTargetController { .. }
        | Effect::DealDamageEach { .. }
        | Effect::DealDamageToEachOpponentAndPlaneswalkerDamagedThisGame { .. }
        | Effect::DealDamageToEventSourceOrController { .. } => start(state, res, op),
        Effect::PreventDamageDivided { .. } => {
            divided::shield(state, res);
            None
        }
        Effect::PreventNextDamageToAttached { amount } => {
            attached_shield::add(state, res, amount);
            None
        }
        Effect::GainLife { amount } => {
            let n = amount2(&amount, state, you, res) as i32;
            gain_life(state, you, n);
            None
        }
        Effect::GainLifeFor { amount, who } => {
            // Every amount is read before anybody's life changes.
            let gains: Vec<(PlayerId, i32)> = super::players_of(who, state, you, res)
                .into_iter()
                .map(|p| {
                    (
                        p,
                        super::amount_for_player(&amount, state, you, res, p) as i32,
                    )
                })
                .collect();
            for (player, n) in gains {
                gain_life(state, player, n);
            }
            None
        }
        Effect::GainLifeDoubleX => {
            let n = res.x.unwrap_or(0).saturating_mul(2) as i32;
            gain_life(state, you, n);
            None
        }
        Effect::SetLifeTotal { who, amount } | Effect::RaiseLifeTotalTo { who, amount } => {
            let raise_only = matches!(op, Effect::RaiseLifeTotalTo { .. });
            let mut changes: Vec<(PlayerId, i32)> = super::players_of(who, state, you, res)
                .into_iter()
                .map(|player| {
                    let target = life_of(&amount, state, you, res, player).unwrap_or_else(|| {
                        i32::try_from(amount_for_player(&amount, state, you, res, player))
                            .unwrap_or(i32::MAX)
                    });
                    let current = state.players[usize::from(player.get())].life;
                    (player, target.saturating_sub(current))
                })
                .filter(|(_, change)| !raise_only || *change > 0)
                .collect();
            if state.two_headed_giant() {
                changes.sort_by_key(|&(head, _)| state.apnap_distance(head));
            }
            set_totals(state, res, changes)
        }
        Effect::PlayersWhoCastRevealedNameThisTurnLoseLife { who, amount } => {
            let mut names = Vec::new();
            for entry in super::this_way::entries(state, res) {
                if let GameEvent::Revealed { cards, .. } = &entry.event {
                    for &card in cards {
                        if let Some(name) = state
                            .object(card)
                            .map(|object| object.characteristics().name)
                            && !names.contains(&name)
                        {
                            names.push(name);
                        }
                    }
                }
            }
            let journal = state.journal.entries();
            let start = journal
                .iter()
                .rposition(|entry| matches!(entry.event, GameEvent::TurnStarted { .. }))
                .unwrap_or(0);
            let losses: Vec<(PlayerId, i32)> = super::players_of(who, state, you, res)
                .into_iter()
                .filter(|player| {
                    journal[start..].iter().any(|entry| {
                        let GameEvent::SpellCast {
                            object,
                            player: caster,
                            ..
                        } = &entry.event
                        else {
                            return false;
                        };
                        if caster != player {
                            return false;
                        }
                        state
                            .damage_source(*object, None)
                            .is_some_and(|spell| names.contains(&spell.characteristics().name))
                    })
                })
                .map(|player| {
                    (
                        player,
                        super::amount_for_player(&amount, state, you, res, player) as i32,
                    )
                })
                .collect();
            for (player, loss) in losses {
                state.change_life(player, -loss, Cause::Effect);
            }
            None
        }
        Effect::LoseLife { amount, target } => {
            // Every amount is read before anybody's life changes.
            let losses: Vec<(PlayerId, i32)> = super::players_of(target, state, you, res)
                .into_iter()
                .map(|p| {
                    (
                        p,
                        super::amount_for_player(&amount, state, you, res, p) as i32,
                    )
                })
                .collect();
            // "Can't lose life" is the door's to answer, for this loss as
            // for damage.
            for (player, n) in losses {
                state.change_life(player, -n, Cause::Effect);
            }
            None
        }
        Effect::GrantSpecialActionUntilEndOfTurn {
            timing,
            cost,
            effect,
        } => {
            grant_action(state, res, timing, cost, effect);
            None
        }
        Effect::LoseHalfLife { player } => {
            // Both heads see the same pre-event life total (CR 810.9a).
            let losses: smallvec::SmallVec<[_; 4]> = super::players_of(player, state, you, res)
                .into_iter()
                .map(|p| {
                    let life = state.players[usize::from(p.get())].life;
                    (p, u32::try_from(life).unwrap_or(0).div_ceil(2) as i32)
                })
                .collect();
            for (p, loss) in losses {
                state.change_life(p, -loss, Cause::Effect);
            }
            None
        }
        Effect::PreventNextDamage { target, amount }
        | Effect::PreventNextAmountWithThen { target, amount, .. }
        | Effect::RedirectNextDamage { target, amount, .. } => {
            if matches!(target, TargetSpec::ThisObject)
                && !super::subjects::source(state, res)
                    .is_some_and(|r| super::subjects::on_battlefield(state, r))
            {
                return None;
            }
            let n = amount2(&amount, state, you, res);
            if n == 0 {
                return None;
            }
            let kind = if let Effect::RedirectNextDamage { to, .. } = op {
                let to = super::players_of(to, state, you, res).first().copied()?;
                ShieldKind::RedirectNext { remaining: n, to }
            } else if let Effect::PreventNextAmountWithThen { then, .. } = op {
                ShieldKind::NextAmountWithThen {
                    remaining: n,
                    then,
                    origin_source: res.source,
                    origin_version: super::source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version)),
                    text: res.text,
                }
            } else {
                ShieldKind::Next(n)
            };
            for recipient in recipients(state, res, you, target) {
                let protects = match recipient {
                    DamageTarget::Player(player) => Shielded::Player(player),
                    DamageTarget::Object(id) => match state.object(id) {
                        Some(obj) => Shielded::Object(id, obj.version),
                        None => continue,
                    },
                };
                let origin = origin(state, res);
                state.shields.push_from(
                    Shield {
                        protects,
                        kind,
                        controller: you,
                    },
                    Some(origin),
                );
            }
            None
        }
        Effect::PreventAllCombatDamageThisTurn => {
            let origin = origin(state, res);
            state.shields.push_from(
                Shield {
                    protects: Shielded::Everything,
                    kind: ShieldKind::AllCombat,
                    controller: you,
                },
                Some(origin),
            );
            None
        }
        Effect::PreventNextDamageFromTarget { gain_life } => {
            let id = *res.targets.first()?;
            let reference = state.source_identity(id)?;
            let source = crate::prevention::ChosenSource::new_with_context(
                state,
                reference,
                &Filter::Any,
                you,
                res.rule_context(),
            )?;
            let origin = origin(state, res);
            state.shields.push_from(
                Shield {
                    protects: Shielded::Everything,
                    kind: ShieldKind::NextFrom {
                        source,
                        all_but: 0,
                        gain_life,
                        combat_only: false,
                    },
                    controller: you,
                },
                Some(origin),
            );
            None
        }
        Effect::PreventFromChosenSourceWithLifeCondition {
            target,
            sources,
            gain_life_sources,
        } => {
            let protects = match target {
                None => vec![Shielded::Everything],
                Some(spec) => recipients(state, res, you, spec)
                    .into_iter()
                    .filter_map(|recipient| match recipient {
                        DamageTarget::Player(player) => Some(Shielded::Player(player)),
                        DamageTarget::Object(id) => state
                            .object(id)
                            .map(|obj| Shielded::Object(id, obj.version)),
                    })
                    .collect(),
            };
            if protects.is_empty() {
                return None;
            }
            let chosen_color = res.source_chosen_color(state);
            let chosen_subtype = res.source_chosen_subtype(state);
            let options = crate::prevention::source_options_with_choices(
                state,
                sources,
                you,
                res.rule_context(),
                chosen_color,
                chosen_subtype,
            );
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::ShieldFromChosenSourceWithLifeCondition {
                protects,
                sources,
                gain_life_sources,
            });
            Some(Pending::ChooseDamageSource {
                player: you,
                choice: state.next_source_choice(),
                options,
            })
        }
        // The source is chosen as this resolves (CR 609.7a), and the choice
        // is an instruction, so `min: 1`; with no source to choose there is
        // no shield and no question (CR 609.3).
        Effect::ChooseDamageSourcePreventAllThisTurn
        | Effect::ChooseDamageSourcePreventAllThisTurnMatching(_)
        | Effect::PreventNextFromChosenSource { .. }
        | Effect::PreventFromChosenSource { .. } => {
            let (protects, next_only, sources, combat_only, all_but, gain_life) = match op {
                Effect::PreventNextFromChosenSource {
                    sources,
                    combat_only,
                    all_but,
                    gain_life,
                } => (
                    vec![Shielded::Player(you)],
                    true,
                    sources,
                    combat_only,
                    all_but,
                    gain_life,
                ),
                Effect::ChooseDamageSourcePreventAllThisTurnMatching(sources) => {
                    (vec![Shielded::Everything], false, sources, false, 0, false)
                }
                Effect::ChooseDamageSourcePreventAllThisTurn => (
                    vec![Shielded::Everything],
                    false,
                    &Filter::Any,
                    false,
                    0,
                    false,
                ),
                Effect::PreventFromChosenSource {
                    target,
                    sources,
                    next_only,
                    combat_only,
                    all_but,
                    gain_life,
                } => {
                    let protected = match target {
                        None => vec![Shielded::Everything],
                        Some(spec) => recipients(state, res, you, spec)
                            .into_iter()
                            .filter_map(|recipient| match recipient {
                                DamageTarget::Player(player) => Some(Shielded::Player(player)),
                                DamageTarget::Object(id) => state
                                    .object(id)
                                    .map(|obj| Shielded::Object(id, obj.version)),
                            })
                            .collect(),
                    };
                    (
                        protected,
                        next_only,
                        sources,
                        combat_only,
                        all_but,
                        gain_life,
                    )
                }
                _ => unreachable!("chosen-source shield effect"),
            };
            if protects.is_empty() {
                return None;
            }
            let chosen_color = res.source_chosen_color(state);
            let chosen_subtype = res.source_chosen_subtype(state);
            let options = crate::prevention::source_options_with_choices(
                state,
                sources,
                you,
                res.rule_context(),
                chosen_color,
                chosen_subtype,
            );
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::ShieldFromChosenSource {
                protects,
                next_only,
                sources,
                combat_only,
                all_but,
                gain_life,
            });
            Some(Pending::ChooseDamageSource {
                player: you,
                choice: state.next_source_choice(),
                options,
            })
        }
        Effect::PreventNextFromMatchingSources {
            target,
            sources,
            combat_only,
        }
        | Effect::PreventAllDamageFromMatchingThisTurn {
            target,
            sources,
            combat_only,
        } => {
            let next_only = matches!(op, Effect::PreventNextFromMatchingSources { .. });
            let protects = match target {
                None => vec![Shielded::Everything],
                Some(spec) => recipients(state, res, you, spec)
                    .into_iter()
                    .filter_map(|recipient| match recipient {
                        DamageTarget::Player(player) => Some(Shielded::Player(player)),
                        DamageTarget::Object(id) => state
                            .object(id)
                            .map(|obj| Shielded::Object(id, obj.version)),
                    })
                    .collect(),
            };
            if protects.is_empty() {
                return None;
            }
            let chosen_color = crate::eval::filter_reads_chosen_color(sources)
                .then(|| res.source_chosen_color(state))
                .flatten();
            let chosen_subtype = crate::eval::filter_reads_chosen_subtype(sources)
                .then(|| res.source_chosen_subtype(state))
                .flatten();
            let kind = if next_only {
                ShieldKind::NextMatching {
                    sources,
                    combat_only,
                    chosen_color,
                    chosen_subtype,
                    text: res.text,
                    this: res.source,
                }
            } else {
                ShieldKind::AllMatching {
                    sources,
                    combat_only,
                    chosen_color,
                    chosen_subtype,
                    text: res.text,
                    this: res.source,
                }
            };
            let origin = origin(state, res);
            for protected in protects {
                state.shields.push_from(
                    Shield {
                        protects: protected,
                        kind,
                        controller: you,
                    },
                    Some(origin),
                );
            }
            None
        }
        // Jade Monolith: the creature is the target (still legal, or this
        // would not be resolving), and the source is chosen now, as the
        // prevention sibling's is (CR 609.7a) — any source at all.
        Effect::RedirectNextFromChosenSource { target } => {
            let DamageTarget::Object(id) = *recipients(state, res, you, target).first()? else {
                return None;
            };
            let version = state.object(id)?.version;
            let options = crate::prevention::source_options(state, &Filter::Any, you, res.source);
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::RedirectFromChosenSource {
                protects: Shielded::Object(id, version),
            });
            Some(Pending::ChooseDamageSource {
                player: you,
                choice: state.next_source_choice(),
                options,
            })
        }
        Effect::RedirectNextDamageTo {
            from,
            choose_source,
            amount,
            to,
        } => {
            let n = amount2(&amount, state, you, res);
            if n == 0 {
                return None;
            }
            let (protects, consumed_first) = match from {
                TargetSpec::ThisObject => {
                    let src = super::subjects::source(state, res)
                        .filter(|r| super::subjects::on_battlefield(state, *r))?;
                    (vec![Shielded::Object(src.object, src.version)], false)
                }
                TargetSpec::Object(f) if *f == Filter::AttachedToBySource => {
                    let host = state.object(res.source)?.attached_to?;
                    let obj = state.object(host)?;
                    if obj.zone != crate::zone::Zone::Battlefield {
                        return None;
                    }
                    (vec![Shielded::Object(host, obj.version)], false)
                }
                TargetSpec::PlayerOrObject(f)
                    if *f == Filter::ControlledByYou && choose_source.is_some() =>
                {
                    (vec![Shielded::PlayerOrControlledPermanents(you)], false)
                }
                TargetSpec::Player(rel) => (
                    super::players_of(rel, state, you, res)
                        .into_iter()
                        .map(Shielded::Player)
                        .collect(),
                    false,
                ),
                TargetSpec::EventObject => (
                    recipients(state, res, you, from)
                        .into_iter()
                        .filter_map(|r| match r {
                            DamageTarget::Player(p) => Some(Shielded::Player(p)),
                            DamageTarget::Object(id) => {
                                state.object(id).map(|o| Shielded::Object(id, o.version))
                            }
                        })
                        .collect(),
                    false,
                ),
                _ => {
                    let from_list = recipients(state, res, you, from);
                    let use_single_first = !res.second_targets.is_empty()
                        || !res.subject.second_players().is_empty()
                        || res.targets.len() >= 2;
                    let shielded: Vec<Shielded> = from_list
                        .into_iter()
                        .take(if use_single_first { 1 } else { usize::MAX })
                        .filter_map(|r| match r {
                            DamageTarget::Player(p) => Some(Shielded::Player(p)),
                            DamageTarget::Object(id) => {
                                state.object(id).map(|o| Shielded::Object(id, o.version))
                            }
                        })
                        .collect();
                    (shielded, true)
                }
            };
            if protects.is_empty() {
                return None;
            }
            let dest = if consumed_first {
                if let Some(&id) = res.second_targets.first() {
                    Some(DamageTarget::Object(id))
                } else if let Some(p) = res.subject.second_players().iter().next() {
                    Some(DamageTarget::Player(p))
                } else if res.targets.len() >= 2 {
                    Some(DamageTarget::Object(res.targets[1]))
                } else {
                    recipients(state, res, you, to).first().copied()
                }
            } else {
                recipients(state, res, you, to).first().copied()
            }?;
            let to_version = match dest {
                DamageTarget::Player(p) => {
                    if state.has_left(p) {
                        return None;
                    }
                    None
                }
                DamageTarget::Object(id) => {
                    let obj = state.object(id)?;
                    if obj.zone != crate::zone::Zone::Battlefield {
                        return None;
                    }
                    Some(obj.version)
                }
            };
            if let Some(sources) = choose_source {
                let chosen_color = res.source_chosen_color(state);
                let chosen_subtype = res.source_chosen_subtype(state);
                let options = crate::prevention::source_options_with_choices(
                    state,
                    sources,
                    you,
                    res.rule_context(),
                    chosen_color,
                    chosen_subtype,
                );
                if options.is_empty() {
                    return None;
                }
                res.awaiting = Some(AwaitingOp::RedirectNextToChosenSource {
                    protects,
                    sources,
                    remaining: n,
                    to: dest,
                    to_version,
                });
                return Some(Pending::ChooseDamageSource {
                    player: you,
                    choice: state.next_source_choice(),
                    options,
                });
            }
            let shield_origin = origin(state, res);
            for protected in protects {
                state.shields.push_from(
                    Shield {
                        protects: protected,
                        kind: ShieldKind::RedirectNextTo {
                            remaining: n,
                            to: dest,
                            to_version,
                            source: None,
                        },
                        controller: you,
                    },
                    Some(shield_origin),
                );
            }
            None
        }
        Effect::PreventNextFromChosenSourceWithThen {
            target,
            sources,
            combat_only,
            then,
        } => {
            let protects: Vec<Shielded> = match target {
                TargetSpec::AnyTarget if !res.targeted => vec![Shielded::Everything],
                TargetSpec::PlayerOrObject(f) if *f == Filter::ControlledByYou && !res.targeted => {
                    vec![Shielded::PlayerOrControlledPermanents(you)]
                }
                spec => recipients(state, res, you, spec)
                    .into_iter()
                    .filter_map(|recipient| match recipient {
                        DamageTarget::Player(player) => Some(Shielded::Player(player)),
                        DamageTarget::Object(id) => state
                            .object(id)
                            .map(|obj| Shielded::Object(id, obj.version)),
                    })
                    .collect(),
            };
            if protects.is_empty() {
                return None;
            }
            let chosen_color = res.source_chosen_color(state);
            let chosen_subtype = res.source_chosen_subtype(state);
            let options = crate::prevention::source_options_with_choices(
                state,
                sources,
                you,
                res.rule_context(),
                chosen_color,
                chosen_subtype,
            );
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::ShieldNextWithThenFromChosenSource {
                protects,
                sources,
                combat_only,
                then,
            });
            Some(Pending::ChooseDamageSource {
                player: you,
                choice: state.next_source_choice(),
                options,
            })
        }
        _ => unreachable!("not a life/damage effect"),
    }
}

/// State retained while a damage instruction asks replacement questions.
#[derive(Clone, Debug, Hash)]
pub struct DamageResolution {
    work: DamageWork,
    after: AfterDamage,
}

impl DamageResolution {
    pub(super) fn finish_immediately(&mut self, state: &mut GameState) {
        self.work.finish_cost_damage(state);
    }
}

#[derive(Clone, Debug, Hash)]
enum AfterDamage {
    Done,
    CappedLifeGain {
        recipient: DamageTarget,
        before_cap: i32,
    },
    BottomOfLibrary {
        player: PlayerId,
        cards: Vec<ObjectId>,
    },
}

fn grant_action(
    state: &mut GameState,
    res: &Resolution,
    timing: baylee_cards_dsl::SpecialActionTiming,
    cost: baylee_cards_dsl::SpecialActionCost,
    effect: baylee_cards_dsl::SpecialActionEffect,
) {
    use crate::choice::{GrantedActionKind, GrantedActionOffer};
    use baylee_cards_dsl::SpecialActionEffect;
    use baylee_core::ids::{DamageSourceRef, GrantedActionId, TargetRef};
    let Some(source) = source_version(state, res)
        .map(|version| DamageSourceRef {
            object: res.source,
            version,
        })
        .or_else(|| state.source_identity(res.source))
    else {
        return;
    };
    let kinds: Vec<_> = match effect {
        SpecialActionEffect::AddMana { color, amount } => {
            vec![GrantedActionKind::AddMana { color, amount }]
        }
        SpecialActionEffect::PreventNextDamage { target, amount } => {
            let amount = amount2(&amount, state, res.controller, res);
            recipients(state, res, res.controller, target)
                .into_iter()
                .filter_map(|recipient| {
                    let target = match recipient {
                        DamageTarget::Player(player) => TargetRef::Player(player),
                        DamageTarget::Object(object) => {
                            TargetRef::Object(state.source_identity(object)?)
                        }
                    };
                    Some(GrantedActionKind::PreventNextDamage { target, amount })
                })
                .collect()
        }
    };
    for effect in kinds {
        state.grant_action(
            res.controller,
            GrantedActionOffer {
                id: GrantedActionId::new(0),
                source,
                ability: resolving_ability(state, res),
                timing,
                cost,
                effect,
            },
        );
    }
}

fn origin(state: &GameState, res: &Resolution) -> ShieldOrigin {
    ShieldOrigin {
        source: res.source,
        ability: super::resolving_ability(state, res),
    }
}

fn sacrifice_blocked_event(
    state: &mut GameState,
    res: &mut Resolution,
    amount: &Amount,
) -> Option<Pending> {
    let source = res.event_object?;
    // "Sacrifice it": the ability's controller sacrifices, and a player can
    // sacrifice only a permanent they control (CR 701.21a). A Goblin taken
    // from them before this resolves is not sacrificed, so "if you do" fails.
    if state
        .object(source)
        .is_none_or(|object| object.controller != res.controller)
    {
        return None;
    }
    let before = state.object(source).map(|object| object.version);
    let identity = event_object_identity(state, res);
    let damage = amount2(amount, state, res.controller, res);
    // Capture the combat relation before sacrificing clears it. DamageWork
    // retains only those recipients still present as these incarnations.
    let mut assignments: Vec<_> = state
        .combat
        .blockers_of(source)
        .into_iter()
        .map(|blocker| assignment(state, res, source, DamageTarget::Object(blocker), damage))
        .collect();
    for assignment in &mut assignments {
        assignment.source_version = identity.map(|(version, _)| version);
    }
    crate::aura_bindings::sacrifice_event(state, res);
    if state.object(source).is_some_and(|object| {
        Some(object.version) == before && object.zone == crate::zone::Zone::Battlefield
    }) {
        return None;
    }
    let cause = batch57::cause(state, res);
    let mut work = DamageWork::new(state, assignments);
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(
        state,
        res,
        DamageResolution {
            work,
            after: AfterDamage::Done,
        },
    )
}

fn start(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    let mut assignments = assignments(state, res, op);
    if matches!(op, Effect::Fight { .. }) {
        // "A creature that fought this way": both did, whatever their power,
        // or neither (CR 701.14b).
        for fought in &assignments {
            if let DamageTarget::Object(fought) = fought.recipient {
                res.subject.note_captured_ids(&[fought]);
            }
        }
    }
    if let Some(held) = &mut res.subject.held_damage {
        held.append(&mut assignments);
        return None;
    }
    // COMPAT(rules_revision 6): from it `damage_together::program` folds the
    // whole sentence, targets included.
    if state.rules_revision < 6
        && let Some(players) = simultaneous_player_half(res, op)
    {
        assignments.extend(self::assignments(state, res, players));
        // The documented creature/player pair is one damage instruction.
        // Keep the PC on its final operation even while replacement choices
        // suspend it; all completion paths then advance once as usual.
        res.pc += 1;
    }
    let after = if matches!(
        op,
        Effect::DealDamageWithCappedLifeGain { .. } | Effect::DealDamageWithLimitedLifeGain { .. }
    ) {
        let recipient = assignments.first()?.recipient;
        let before_cap = match recipient {
            DamageTarget::Player(p) => state.players[usize::from(p.get())].life.max(0),
            DamageTarget::Object(id) => state.object(id).map_or(0, |o| {
                if o.characteristics().types.contains(TypeSet::PLANESWALKER) {
                    i32::from(o.counters.get(baylee_cards_dsl::CounterKind::Loyalty))
                } else {
                    i32::MAX
                }
            }),
        };
        let before_cap = if let Effect::DealDamageWithLimitedLifeGain { life_limit, .. } = op {
            before_cap.min(
                i32::try_from(amount2(&life_limit, state, res.controller, res)).unwrap_or(i32::MAX),
            )
        } else {
            before_cap
        };
        AfterDamage::CappedLifeGain {
            recipient,
            before_cap,
        }
    } else {
        AfterDamage::Done
    };
    let cause = batch57::cause(state, res);
    let mut work = DamageWork::new(state, assignments);
    if let Effect::DealDamageWithoutPreventionOrRedirection { recipients, .. } = op {
        work = work.with_recipient_lock(recipients, res.controller, res.rule_context());
    }
    if matches!(op, Effect::DealDamageWithoutPrevention { .. }) {
        work = work.with_unpreventable();
    }
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(state, res, DamageResolution { work, after })
}

/// Deals the damage several instructions determined as one event
/// (`resolve::damage_together`).
pub(super) fn deal_together(
    state: &mut GameState,
    res: &mut Resolution,
    assignments: Vec<Assignment>,
) -> Option<Pending> {
    let cause = batch57::cause(state, res);
    let mut work = DamageWork::new(state, super::damage_together::one_amount_each(assignments));
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(
        state,
        res,
        DamageResolution {
            work,
            after: AfterDamage::Done,
        },
    )
}

/// One sentence of damage, each part counted before any of it is dealt
/// (CR 608.2h).
pub(super) fn sentence(
    state: &mut GameState,
    res: &mut Resolution,
    parts: &'static [Effect],
) -> Option<Pending> {
    let mut all = Vec::new();
    for part in parts {
        all.append(&mut assignments(state, res, *part));
    }
    if let Some(held) = &mut res.subject.held_damage {
        held.append(&mut all);
        return None;
    }
    deal_together(state, res, all)
}

/// Reveal until a land, deal the resulting damage, then order those same cards
/// onto the bottom. The damage continuation retains the cards even when a
/// replacement effect suspends the instruction.
pub(super) fn reveal_until_land(
    state: &mut GameState,
    res: &mut Resolution,
    target: TargetSpec,
) -> Option<Pending> {
    let you = res.controller;
    let library: Vec<ObjectId> = state.zones.list(ZoneLocation::Library(you)).clone();
    let mut revealed = Vec::new();
    let mut nonland_count = 0u32;
    let mut is_mountain = false;
    for &card in library.iter().rev() {
        revealed.push(card);
        let Some(o) = state.object(card) else {
            continue;
        };
        let chars = o.characteristics();
        if chars.types.contains(TypeSet::LAND) {
            is_mountain = chars
                .subtypes
                .contains(baylee_core::generated::subtypes::land::MOUNTAIN);
            break;
        }
        nonland_count += 1;
    }
    if !revealed.is_empty() {
        state.journal.record(GameEvent::Revealed {
            player: you,
            cards: revealed.clone(),
        });
    }
    let damage = if is_mountain {
        nonland_count.saturating_mul(2)
    } else {
        nonland_count
    };
    let assignments = assignments(
        state,
        res,
        Effect::DealDamage {
            target,
            amount: baylee_cards_dsl::Amount::Fixed(damage),
        },
    );
    let cause = batch57::cause(state, res);
    let mut work = DamageWork::new(state, assignments);
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(
        state,
        res,
        DamageResolution {
            work,
            after: AfterDamage::BottomOfLibrary {
                player: you,
                cards: revealed,
            },
        },
    )
}

/// The DSL spells one untargeted creature-and-player damage sentence as
/// this adjacent pair. Other instructions and differing amounts delimit it.
fn simultaneous_player_half(res: &Resolution, op: Effect) -> Option<Effect> {
    if res.targeted {
        return None;
    }
    let Effect::DealDamageEach { amount, .. } = op else {
        return None;
    };
    let next = *res.effects.get(res.pc + 1)?;
    match next {
        Effect::DealDamage {
            amount: next_amount,
            target:
                TargetSpec::Player(
                    PlayerRel::You
                    | PlayerRel::Opponent
                    | PlayerRel::EachOpponent
                    | PlayerRel::EachPlayer
                    | PlayerRel::EachOtherPlayer,
                ),
        } if amount == next_amount => Some(next),
        _ => None,
    }
}

fn finish_or_suspend(
    state: &mut GameState,
    res: &mut Resolution,
    mut damage: DamageResolution,
) -> Option<Pending> {
    if let Some(pending) = damage.work.advance(state) {
        res.awaiting = Some(AwaitingOp::Damage(Box::new(damage)));
        return Some(pending);
    }
    after_damage(state, res, &damage)
}

fn after_damage(
    state: &mut GameState,
    res: &mut Resolution,
    damage: &DamageResolution,
) -> Option<Pending> {
    match &damage.after {
        AfterDamage::Done => {}
        AfterDamage::CappedLifeGain {
            recipient,
            before_cap,
        } => {
            state.refresh_characteristics();
            let cap = match recipient {
                DamageTarget::Object(_) => target_chars(res, state)
                    .filter(|c| c.types.contains(TypeSet::CREATURE))
                    .map_or(*before_cap, |c| {
                        (*before_cap).min(i32::from(c.toughness.unwrap_or(0)).max(0))
                    }),
                DamageTarget::Player(_) => *before_cap,
            };
            gain_life(
                state,
                res.controller,
                i32::try_from(damage.work.dealt())
                    .unwrap_or(i32::MAX)
                    .min(cap),
            );
        }
        AfterDamage::BottomOfLibrary { player, cards } => {
            if cards.len() > 1 {
                res.awaiting = Some(AwaitingOp::DigBottom);
                let n = u32::try_from(cards.len()).unwrap_or(u32::MAX);
                return Some(Pending::Arrange {
                    player: *player,
                    cards: cards.clone(),
                    piles: vec![ArrangePile::all_of(ArrangePlace::LibraryBottom, n)],
                    prompt: ArrangePrompt::Order,
                });
            }
            for &card in cards {
                let _ = state.move_object(
                    card,
                    ZoneLocation::Library(*player),
                    ZonePosition::Bottom,
                    Cause::Effect,
                );
            }
        }
    }
    None
}

pub(crate) fn resume_damage(
    state: &mut GameState,
    res: &mut Resolution,
    answer: &crate::choice::PlayerAction,
) -> Flow {
    let Some(AwaitingOp::Damage(mut damage)) = res.awaiting.take() else {
        unreachable!("damage suspended")
    };
    if let Some(pending) = damage.work.answer(state, answer) {
        res.awaiting = Some(AwaitingOp::Damage(damage));
        return Flow::Wait(pending);
    }
    if let Some(pending) = after_damage(state, res, &damage) {
        return Flow::Wait(pending);
    }
    res.pc += 1;
    run(state, res)
}

impl DamageResolution {
    pub(crate) fn fingerprint(&self) -> u64 {
        crate::state::structural_fingerprint(self)
    }

    pub(crate) fn is_waiting_yes_no(&self) -> bool {
        self.work.is_waiting_yes_no()
    }
}

pub(crate) fn refresh_damage(state: &mut GameState, res: &mut Resolution) -> Flow {
    let Some(AwaitingOp::Damage(mut damage)) = res.awaiting.take() else {
        unreachable!("damage suspended")
    };
    if let Some(pending) = damage.work.refresh(state) {
        res.awaiting = Some(AwaitingOp::Damage(damage));
        return Flow::Wait(pending);
    }
    if let Some(pending) = after_damage(state, res, &damage) {
        return Flow::Wait(pending);
    }
    res.pc += 1;
    run(state, res)
}

/// Prevention bought during this instruction belongs only to its damage.
pub(super) fn damage_with_payment(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    damage: u32,
    paid: u32,
) -> Option<Pending> {
    let origin = origin(state, res);
    let assignment = assignment(state, res, res.source, DamageTarget::Player(player), damage);
    let cause = batch57::cause(state, res);
    let mut work =
        DamageWork::new(state, vec![assignment]).with_paid_prevention(paid, origin, player);
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(
        state,
        res,
        DamageResolution {
            work,
            after: AfterDamage::Done,
        },
    )
}

fn assignment(
    state: &GameState,
    res: &Resolution,
    source: ObjectId,
    recipient: DamageTarget,
    amount: u32,
) -> Assignment {
    let version = if source == res.source {
        source_version(state, res)
    } else {
        None
    };
    Assignment {
        source,
        source_version: version,
        recipient,
        amount,
        is_combat: false,
    }
}

#[allow(clippy::too_many_lines)] // the damage op family is one collection table
fn assignments(state: &GameState, res: &Resolution, op: Effect) -> Vec<Assignment> {
    let you = res.controller;
    let for_spec = |source, n, spec| {
        recipients(state, res, you, spec)
            .into_iter()
            .map(|to| assignment(state, res, source, to, n))
            .collect::<Vec<_>>()
    };
    match op {
        // Each recipient's amount is determined as the effect is applied
        // (CR 608.2h), before any of it is dealt; a player recipient's
        // through `amount_for_player` ("that player", Typhoon).
        Effect::DamagePermanentAndController {
            target,
            permanent_amount,
            controller_amount,
        } => {
            let reference = if target == TargetSpec::EventObject {
                super::subjects::event(state, res)
            } else {
                super::zones::spec_object(state, res, target)
                    .and_then(|id| super::subjects::target(state, res, id))
            };
            let Some(reference) = reference else {
                return Vec::new();
            };
            // An untargeted blocked or blocking creature can have left. Its
            // last controller is still known, but its new incarnation cannot
            // receive the damage (CR 608.2h, 400.7).
            let Some(permanent) = state.source_object(reference) else {
                return Vec::new();
            };
            let mut result = Vec::with_capacity(2);
            if super::subjects::on_battlefield(state, reference) {
                result.push(assignment(
                    state,
                    res,
                    res.source,
                    DamageTarget::Object(reference.object),
                    amount2(&permanent_amount, state, you, res),
                ));
            }
            result.push(assignment(
                state,
                res,
                res.source,
                DamageTarget::Player(permanent.controller),
                super::amount_for_player(&controller_amount, state, you, res, permanent.controller),
            ));
            result
        }
        Effect::DealDamageToBothTargetInstances { amount } => {
            let first = recipients(state, res, you, TargetSpec::AnyTarget);
            first
                .into_iter()
                .chain(res.second_targets.iter().copied().map(DamageTarget::Object))
                .chain(
                    res.subject
                        .second_players()
                        .iter()
                        .map(DamageTarget::Player),
                )
                .map(|to| {
                    let n = match to {
                        DamageTarget::Player(player) => {
                            super::amount_for_player(&amount, state, you, res, player)
                        }
                        DamageTarget::Object(_) => amount2(&amount, state, you, res),
                    };
                    assignment(state, res, res.source, to, n)
                })
                .fold(Vec::<Assignment>::new(), |mut assignments, next| {
                    if let Some(existing) = assignments
                        .iter_mut()
                        .find(|a| a.recipient == next.recipient)
                    {
                        existing.amount = existing.amount.saturating_add(next.amount);
                    } else {
                        assignments.push(next);
                    }
                    assignments
                })
        }
        Effect::GrantorDealsDamage { amount, target } => {
            let Some(grantor) = super::granted_source(state, res.on_stack) else {
                return Vec::new();
            };
            recipients(state, res, you, target)
                .into_iter()
                .map(|to| {
                    let n = match to {
                        DamageTarget::Player(player) => {
                            super::amount_for_player(&amount, state, you, res, player)
                        }
                        DamageTarget::Object(_) => amount2(&amount, state, you, res),
                    };
                    Assignment {
                        source: grantor.object,
                        source_version: Some(grantor.version),
                        recipient: to,
                        amount: n,
                        is_combat: false,
                    }
                })
                .collect()
        }
        Effect::DealDamage { amount, target }
        | Effect::DealDamageWithoutPreventionOrRedirection { amount, target, .. }
        | Effect::DealDamageWithoutPrevention { amount, target } => {
            recipients(state, res, you, target)
                .into_iter()
                .map(|to| {
                    let n = match to {
                        DamageTarget::Player(player) => {
                            super::amount_for_player(&amount, state, you, res, player)
                        }
                        DamageTarget::Object(_) => amount2(&amount, state, you, res),
                    };
                    assignment(state, res, res.source, to, n)
                })
                .collect()
        }
        Effect::DealDamageWithCappedLifeGain { amount }
        | Effect::DealDamageWithLimitedLifeGain { amount, .. } => for_spec(
            res.source,
            amount2(&amount, state, you, res),
            TargetSpec::AnyTarget,
        ),
        Effect::DealDamageEvenly { amount, target } => {
            let targets = recipients(state, res, you, target);
            let count = u32::try_from(targets.len()).unwrap_or(u32::MAX);
            let share = amount2(&amount, state, you, res)
                .checked_div(count)
                .unwrap_or(0);
            targets
                .into_iter()
                .map(|to| assignment(state, res, res.source, to, share))
                .collect()
        }
        Effect::DealDamageToAttached { amount } => {
            let host = crate::eval::attached_for_ability(
                state,
                res.source,
                source_version(state, res),
                source_attachment_lki(state, res.on_stack),
            );
            host.into_iter()
                .map(|host| {
                    assignment(
                        state,
                        res,
                        res.source,
                        DamageTarget::Object(host.id),
                        amount2(&amount, state, you, res),
                    )
                })
                .collect()
        }
        Effect::DealDamageDivided { .. } => divided::shares(state, res)
            .into_iter()
            .map(|(target, n)| assignment(state, res, res.source, target, n))
            .collect(),
        Effect::Fight { fighter, foe } => {
            let (Some(a), Some(b)) = (
                fighting(state, slot_object(state, res, fighter)),
                fighting(state, slot_object(state, res, foe)),
            ) else {
                return Vec::new();
            };
            vec![
                assignment(
                    state,
                    res,
                    a,
                    DamageTarget::Object(b),
                    u32::try_from(power_of(state, a)).unwrap_or(0),
                ),
                assignment(
                    state,
                    res,
                    b,
                    DamageTarget::Object(a),
                    u32::try_from(power_of(state, b)).unwrap_or(0),
                ),
            ]
        }
        // An ability telling its source to deal damage reads that
        // source's last power (CR 608.2h). This is not a fight. A returned
        // permanent cannot receive the return damage (CR 400.7).
        // COMPAT(rules_revision 9): both instructions used to require
        // a live creature and could pick up a new incarnation instead.
        Effect::DamageEqualToPower {
            dealer: TargetSlot::This,
            to,
        } if state.rules_revision >= 9 => {
            let power = state
                .damage_source(res.source, source_version(state, res))
                .and_then(|o| o.characteristics().power)
                .unwrap_or(0);
            slot_object(state, res, to)
                .filter(|&id| {
                    state
                        .object(id)
                        .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                })
                .into_iter()
                .map(|id| {
                    assignment(
                        state,
                        res,
                        res.source,
                        DamageTarget::Object(id),
                        u32::try_from(power).unwrap_or(0),
                    )
                })
                .collect()
        }
        Effect::DamageEqualToPower { dealer, to } => {
            if state.rules_revision >= 9
                && to == TargetSlot::This
                && super::subjects::source_to_affect(state, res).is_none()
            {
                return Vec::new();
            }
            let Some(source) = fighting(state, slot_object(state, res, dealer)) else {
                return Vec::new();
            };
            slot_object(state, res, to)
                .filter(|id| {
                    state
                        .object(*id)
                        .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                })
                .into_iter()
                .map(|id| {
                    assignment(
                        state,
                        res,
                        source,
                        DamageTarget::Object(id),
                        u32::try_from(power_of(state, source)).unwrap_or(0),
                    )
                })
                .collect()
        }
        Effect::DealDamageToAttackedBy {
            attacker,
            by_attacker,
            amount,
        } => aimed::to_attacked(state, res, attacker, by_attacker, &amount),
        Effect::DealDamageExcessToController {
            dealer,
            to,
            amount,
            only_with_trample,
        } => aimed::excess_to_controller(state, res, dealer, to, &amount, only_with_trample),
        Effect::EventObjectDealsDamageEqualToPower { target } => {
            let Some(source) = res.event_object else {
                return Vec::new();
            };
            let identity = event_object_identity(state, res);
            let power = state
                .object(source)
                .filter(|o| {
                    o.zone == crate::zone::Zone::Battlefield
                        && identity.is_none_or(|(v, _)| o.version == v)
                })
                .map(|o| o.characteristics().power.unwrap_or(0))
                .or_else(|| identity.map(|(_, p)| p))
                .or_else(|| {
                    state
                        .ltb_powers
                        .iter()
                        .find(|(id, _)| *id == source)
                        .map(|(_, p)| *p)
                })
                .unwrap_or(0);
            // The event object may share the source's arena handle but be
            // its new incarnation after death (CR 400.7e). This instruction
            // explicitly names that object; ordinary DealDamage names the
            // ability's source instead (CR 113.7a).
            let mut assignments = for_spec(source, u32::try_from(power).unwrap_or(0), target);
            for assignment in &mut assignments {
                assignment.source_version = identity.map(|(version, _)| version);
            }
            assignments
        }
        Effect::EventObjectDealsDamage { amount, target } => {
            let Some(source) = res.event_object else {
                return Vec::new();
            };
            let identity = event_object_identity(state, res);
            let n = amount2(&amount, state, you, res);
            let mut assignments = for_spec(source, n, target);
            for assignment in &mut assignments {
                assignment.source_version = identity.map(|(version, _)| version);
            }
            assignments
        }
        Effect::EventObjectDealsDamageEach {
            amount,
            filter,
            players,
            exclude_event_object,
        } => {
            let Some(source) = res.event_object else {
                return Vec::new();
            };
            let identity = event_object_identity(state, res);
            let n = amount2(&amount, state, you, res);
            let mut targets: Vec<DamageTarget> = state
                .battlefield_seen()
                .filter(|id| {
                    (!exclude_event_object || *id != source)
                        && state.object(*id).is_some_and(|o| {
                            eval::matches_with_context(filter, state, o, you, res.rule_context())
                        })
                })
                .map(DamageTarget::Object)
                .collect();
            if let Some(rel) = players {
                for player in super::players_of(rel, state, you, res) {
                    targets.push(DamageTarget::Player(player));
                }
            }
            targets
                .into_iter()
                .map(|to| {
                    let mut a = assignment(state, res, source, to, n);
                    a.source_version = identity.map(|(version, _)| version);
                    a
                })
                .collect()
        }
        Effect::DealDamageEvenlyToFilter { amount, filter } => {
            let targets: Vec<DamageTarget> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        res.chosen_player.is_none_or(|p| o.controller == p)
                            && eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .map(DamageTarget::Object)
                .collect();
            let count = u32::try_from(targets.len()).unwrap_or(u32::MAX);
            let share = amount2(&amount, state, you, res)
                .checked_div(count)
                .unwrap_or(0);
            targets
                .into_iter()
                .map(|to| assignment(state, res, res.source, to, share))
                .collect()
        }
        Effect::TargetDealsDamageToController { amount } => {
            let Some(source) = fighting(state, res.targets.first().copied()) else {
                return Vec::new();
            };
            let controller = state.object(source).map(|object| object.controller);
            controller
                .into_iter()
                .map(|player| {
                    assignment(
                        state,
                        res,
                        source,
                        DamageTarget::Player(player),
                        amount2(&amount, state, you, res),
                    )
                })
                .collect()
        }
        Effect::DealDamageToTargetController { amount } => res
            .targets
            .first()
            .and_then(|id| state.last_known_controller(*id))
            .map_or_default(|controller| {
                vec![assignment(
                    state,
                    res,
                    res.source,
                    DamageTarget::Player(controller),
                    amount2(&amount, state, you, res),
                )]
            }),
        Effect::DealDamageToEventSourceOrController {
            amount,
            creature_source_takes_damage,
        } => {
            let n = amount2(&amount, state, you, res);
            if n == 0 {
                return Vec::new();
            }
            let Some(event_src_id) = res.event_object else {
                return Vec::new();
            };
            let src_ver = res
                .subject
                .event_source_version
                .or_else(|| super::event_object_identity(state, res).map(|(v, _)| v));
            let recipient = if creature_source_takes_damage {
                // CR 608.2h: Determine whether the prevented damage source was a creature
                // using the LKI of the damage-dealing incarnation. If it was a creature,
                // deal damage to it only if that same incarnation is still on the
                // battlefield — never fall through to its controller.
                let was_creature = state
                    .damage_source(event_src_id, src_ver)
                    .is_some_and(|o| o.characteristics().types.contains(TypeSet::CREATURE));
                if was_creature {
                    let still_here = state.object(event_src_id).is_some_and(|o| {
                        o.zone == crate::zone::Zone::Battlefield
                            && src_ver.is_none_or(|v| o.version == v)
                    });
                    if still_here {
                        DamageTarget::Object(event_src_id)
                    } else {
                        return Vec::new();
                    }
                } else if let Some(ctrl) = super::event_controller_of_resolution(state, res) {
                    DamageTarget::Player(ctrl)
                } else {
                    return Vec::new();
                }
            } else if let Some(ctrl) = super::event_controller_of_resolution(state, res) {
                DamageTarget::Player(ctrl)
            } else {
                return Vec::new();
            };
            vec![assignment(state, res, res.source, recipient, n)]
        }
        Effect::DealDamageToMatchingTargets { amount, filter } => {
            let amount = amount2(&amount, state, you, res);
            res.targets
                .iter()
                .copied()
                .filter(|id| {
                    state.object(*id).is_some_and(|object| {
                        super::matches_in_resolution(filter, state, object, you, res, None)
                    })
                })
                .map(|id| assignment(state, res, res.source, DamageTarget::Object(id), amount))
                .collect()
        }
        Effect::DealDamageEach { amount, filter } => {
            let n = amount2(&amount, state, you, res);
            // COMPAT(rules_revision 9): earlier games skipped battles even
            // when the spell explicitly included them (CR 120.3h).
            let mut types = TypeSet::CREATURE.union(TypeSet::PLANESWALKER);
            if state.rules_revision >= 9 {
                types = types.union(TypeSet::BATTLE);
            }
            state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.characteristics().types.intersects(types)
                            && super::matches_in_resolution(filter, state, o, you, res, None)
                    })
                })
                .map(|id| assignment(state, res, res.source, DamageTarget::Object(id), n))
                .collect()
        }
        Effect::DealDamageToEachOpponentAndPlaneswalkerDamagedThisGame { amount } => {
            let n = amount2(&amount, state, you, res);
            let entries = state.journal.entries();
            let since_source = entries
                .iter()
                .rposition(|e| {
                    matches!(e.event, GameEvent::ZoneChanged { object, .. } if object == res.source)
                })
                .map_or(0, |idx| idx + 1);
            let mut out = Vec::new();
            for seat in 0..state.players.len() {
                let p = PlayerId::new(seat as u8);
                if state.is_opponent(p, you)
                    && !state.has_left(p)
                    && entries[since_source..].iter().any(|e| {
                        matches!(
                            e.event,
                            GameEvent::DamageDealt {
                                source: Some(s),
                                target: DamageTarget::Player(t),
                                amount: dmg,
                                ..
                            } if s == res.source && t == p && dmg > 0
                        )
                    })
                {
                    out.push(assignment(
                        state,
                        res,
                        res.source,
                        DamageTarget::Player(p),
                        n,
                    ));
                }
            }
            for id in state.battlefield_seen() {
                if !state
                    .object(id)
                    .is_some_and(|o| o.characteristics().types.contains(TypeSet::PLANESWALKER))
                {
                    continue;
                }
                let since_pw = entries
                    .iter()
                    .rposition(
                        |e| matches!(e.event, GameEvent::ZoneChanged { object, .. } if object == id),
                    )
                    .map_or(0, |idx| idx + 1);
                let start = since_source.max(since_pw);
                if entries[start..].iter().any(|e| {
                    matches!(
                        e.event,
                        GameEvent::DamageDealt {
                            source: Some(s),
                            target: DamageTarget::Object(t),
                            amount: dmg,
                            ..
                        } if s == res.source && t == id && dmg > 0
                    )
                }) {
                    out.push(assignment(
                        state,
                        res,
                        res.source,
                        DamageTarget::Object(id),
                        n,
                    ));
                }
            }
            out
        }
        _ => unreachable!("damage collection"),
    }
}

pub(super) fn deal_to_players(
    state: &mut GameState,
    res: &mut Resolution,
    shares: &[(PlayerId, u32)],
) -> Option<Pending> {
    let list: Vec<Assignment> = shares
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|&(p, n)| assignment(state, res, res.source, DamageTarget::Player(p), n))
        .collect();
    if list.is_empty() {
        return None;
    }
    let cause = batch57::cause(state, res);
    let mut work = DamageWork::new(state, list);
    if let Some(cause) = cause {
        work = work.with_cause(&cause);
    }
    finish_or_suspend(
        state,
        res,
        DamageResolution {
            work,
            after: AfterDamage::Done,
        },
    )
}

/// Whom `target` names as this resolves: the objects and players an
/// effect that deals damage deals it to, and an effect that prevents
/// damage shields, in the order they are dealt to.
pub(super) fn recipients(
    state: &GameState,
    res: &Resolution,
    you: PlayerId,
    target: TargetSpec,
) -> Vec<DamageTarget> {
    let players = |list: baylee_core::ids::SeatSet| list.iter().map(DamageTarget::Player);
    match target {
        TargetSpec::Player(rel) => super::players_of(rel, state, you, res)
            .into_iter()
            .map(DamageTarget::Player)
            .collect(),
        // "Any target" (CR 115.4) and "target opponent/player or <object>"
        // chose from one set spanning both, so whichever half it landed in
        // is dealt to.
        TargetSpec::AnyTarget | TargetSpec::OpponentOrObject(_) | TargetSpec::PlayerOrObject(_) => {
            res.targets
                .iter()
                .copied()
                .map(DamageTarget::Object)
                .chain(players(res.target_players))
                .collect()
        }
        // Only ever a second instance of "target": the damage goes to what
        // that instance chose, if it chose anything ("up to one").
        TargetSpec::ObjectOfFirstTargetsPlayer(_) | TargetSpec::CardInFirstTargetsGraveyard(_) => {
            res.second_targets
                .first()
                .copied()
                .map(DamageTarget::Object)
                .into_iter()
                .collect()
        }
        // A chosen player is a player. The choice landed in
        // `target_players`, so reading `targets` here would deal to
        // whatever object the spell also happened to point at — or,
        // far more often, to nothing at all. No card in the pool
        // says this yet; they all spell "target opponent" as
        // `Player(Chosen)` with the choice on the ability's
        // `TargetReq`, which is why the catch-all that used to be
        // here could hold this and stay green.
        TargetSpec::AnyPlayer
        | TargetSpec::AnyOpponent
        | TargetSpec::PlayerWhoAttackedThisTurn
        | TargetSpec::ActiveOpponent
        | TargetSpec::AnyTeammate
        | TargetSpec::PlayerWho(_)
        | TargetSpec::OpponentWithMoreThanActivePlayer(_)
        | TargetSpec::OpponentWithMoreThanPlayer(..) => players(res.target_players).collect(),
        // "This creature": the source, which nothing chose (#147, the rule
        // `zones::spec_object` keeps for the moving effects). Rock Hydra's
        // "prevent the next 1 damage that would be dealt to this creature"
        // read `targets`, found nothing, and shielded nobody.
        TargetSpec::ThisObject => super::subjects::source(state, res)
            .filter(|r| super::subjects::on_battlefield(state, *r))
            .map(|r| DamageTarget::Object(r.object))
            .into_iter()
            .collect(),
        // Everything else names an object, and the damage goes to
        // the one(s) that were chosen. Spelled out rather than left to
        // a `_` arm: a new player-flavoured `TargetSpec` would land
        // in a catch-all silently and be dealt to as an object.
        TargetSpec::Object(_)
        | TargetSpec::ObjectOfEachOpponent(_)
        | TargetSpec::ObjectControlledBy(..)
        | TargetSpec::ObjectOfEventPlayer(_)
        | TargetSpec::Spell(_)
        | TargetSpec::StackOrBattlefield(_)
        | TargetSpec::ObjectOrCardInAnyGraveyard(_)
        | TargetSpec::PermanentOrSuspended(_)
        | TargetSpec::CardInGraveyard(..)
        | TargetSpec::CardInPlayersGraveyard(..)
        | TargetSpec::CardInGraveyardBelowEvent(..)
        | TargetSpec::CardInGraveyardBelowValue(..)
        | TargetSpec::AbilityOnStack(_)
        | TargetSpec::SpellOrAbility(_) => res
            .targets
            .iter()
            .copied()
            .map(DamageTarget::Object)
            .collect(),
        // "That creature": chosen when the ability's own target requirement
        // says `EventObject` (Caltrops), and otherwise the object the trigger
        // remembers, which nothing chose. A delayed trigger has no targets at
        // all (CR 603.7c): Dwarven Sea Clan's "deals 2 damage to that
        // creature at end of combat" read `targets`, found nothing, and dealt
        // no damage — the reader `zones::spec_object` keeps for the moving
        // effects was never asked here.
        TargetSpec::EventObject => res
            .targets
            .first()
            .copied()
            .or_else(|| super::zones::spec_object(state, res, target))
            .map(DamageTarget::Object)
            .into_iter()
            .collect(),
    }
}

/// The object a [`TargetSlot`] names as the effect resolves, if there still
/// is one.
///
/// Empty when the slot's target was dropped by CR 608.2b's re-check, and when
/// a "choose up to one" was answered with none — the two are the same fact to
/// every effect that reads it: there is nothing on that side.
fn slot_object(state: &GameState, res: &Resolution, slot: TargetSlot) -> Option<ObjectId> {
    match slot {
        TargetSlot::This => Some(res.source),
        TargetSlot::Attached | TargetSlot::EventObject => super::subjects::slot(state, res, slot)
            .filter(|r| super::subjects::on_battlefield(state, *r))
            .map(|r| r.object),
        other => res.slot_targets(other).first().copied(),
    }
}

/// `id`, if it is still a creature on the battlefield — CR 701.14b's two
/// conditions for a creature to fight at all.
fn fighting(state: &GameState, id: Option<ObjectId>) -> Option<ObjectId> {
    id.filter(|id| {
        state.object(*id).is_some_and(|o| {
            o.zone == crate::zone::Zone::Battlefield
                && o.characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::CREATURE)
        })
    })
}

/// "Damage equal to its power": the projected power, and nought for a
/// negative one (CR 107.1b — a negative number of damage is no damage).
fn power_of(state: &GameState, id: ObjectId) -> i16 {
    state
        .object(id)
        .and_then(|o| o.characteristics().power)
        .map_or(0, |p| p.max(0))
}

pub(super) fn gain_life(state: &mut GameState, player: PlayerId, n: i32) {
    if n <= 0 {
        return;
    }
    state.change_life(player, n, Cause::Effect);
}

#[cfg(any(test, feature = "test-support"))]
pub(super) fn deal_to_object_with_loyalty(
    state: &mut GameState,
    target: ObjectId,
    n: i16,
    source: ObjectId,
) {
    let assignment = Assignment {
        source,
        source_version: None,
        recipient: DamageTarget::Object(target),
        amount: u32::try_from(n).unwrap_or(0),
        is_combat: false,
    };
    assert!(
        DamageWork::new(state, vec![assignment])
            .advance(state)
            .is_none(),
        "fixture needs a damage choice"
    );
}

#[cfg(any(test, feature = "test-support"))]
pub(super) fn deal_to_player(state: &mut GameState, source: ObjectId, player: PlayerId, n: i16) {
    let assignment = Assignment {
        source,
        source_version: None,
        recipient: DamageTarget::Player(player),
        amount: u32::try_from(n).unwrap_or(0),
        is_combat: false,
    };
    assert!(
        DamageWork::new(state, vec![assignment])
            .advance(state)
            .is_none(),
        "fixture needs a damage choice"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{ContinuousEffect, EffectFilter};
    use crate::object::ObjectKind;
    use crate::state::CardLookup;
    use crate::zone::ZoneLocation;
    use baylee_cards_dsl::{Duration, Filter, KeywordSet, Modifier};
    use baylee_core::ids::CardIndex;
    use baylee_core::preset::{
        AIProfile, DeckEntry, FormatId, GamePreset, PrintInfo, SeatCapabilities, SeatController,
        SeatSpec,
    };
    use baylee_core::types::TypeSet;

    struct RegistryLookup;
    impl CardLookup for RegistryLookup {
        fn card(&self, index: CardIndex) -> Option<&'static baylee_cards_dsl::CardDef> {
            baylee_cards::by_index(index)
        }
    }

    fn me() -> PlayerId {
        PlayerId::new(0)
    }

    fn state() -> GameState {
        let forest = baylee_cards::by_oracle_id("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6")
            .expect("registry contains Forest")
            .index;
        let deck: Vec<DeckEntry> = (0..60)
            .map(|_| DeckEntry {
                rule_print: None,
                choices: baylee_core::card_metadata::DeckChoices::default(),
                card: forest,
                print: baylee_core::ids::PrintRef::new(0),
            })
            .collect();
        let seat = || SeatSpec {
            controller: SeatController::Ai(AIProfile::default()),
            capabilities: SeatCapabilities::default(),
            deck: deck.clone(),
            sideboard: vec![],
            commanders: vec![],
            starting_life: None,
            starting_hand: None,
            starting_battlefield: vec![],
            emblems: vec![],
            team: None,
        };
        let preset = GamePreset {
            rules: baylee_core::card_metadata::RulesMetadata::default(),
            format: FormatId::Freeform,
            seed: 4,
            house_rules: crate::engine::testkit::house_rules(),
            modifiers: vec![],
            prints: vec![PrintInfo {
                scryfall_id: uuid::Uuid::nil(),
                lang: "EN".into(),
                finish: baylee_core::preset::Finish::Normal,
            }],
            seats: vec![seat(), seat()],
        };
        GameState::from_preset(&preset, &RegistryLookup).expect("game starts")
    }

    fn permanent(state: &mut GameState, name: &str) -> ObjectId {
        let name = state.names.intern(name);
        state.create_bare(me(), ObjectKind::Permanent, name, ZoneLocation::Battlefield)
    }

    fn life(state: &GameState, player: PlayerId) -> i32 {
        state.players[player.get() as usize].life
    }

    /// "Whenever you gain life" reads the journal, so a gain of nothing has
    /// to leave nothing behind: a lifelink source dealing 0 damage, a
    /// `GainLife` with an [`Amount`] that counted an empty board, and every
    /// negative that arithmetic can hand this door would otherwise fire a
    /// trigger the player never earned — and the negative one would *take*
    /// life through the gain door.
    #[test]
    fn gaining_no_life_is_neither_a_change_nor_an_event() {
        let mut state = state();
        let start = life(&state, me());
        let entries = state.journal.len();

        gain_life(&mut state, me(), 0);
        gain_life(&mut state, me(), -3);

        assert_eq!(life(&state, me()), start, "no life moved");
        assert_eq!(state.journal.len(), entries, "and nothing was recorded");

        gain_life(&mut state, me(), 3);
        assert_eq!(life(&state, me()), start + 3);
        assert_eq!(state.journal.len(), entries + 1);
        assert!(
            matches!(
                state.journal.entries().last().expect("an entry").event,
                GameEvent::LifeChanged { player, old, new, .. }
                    if player == me() && old == start && new == start + 3
            ),
            "a life change carries both totals, because the triggers that \
             read it care by how much"
        );
    }

    /// Damage to a player is two events and not one: CR 120.3c reduces the
    /// life total, and the damage itself is what "whenever a source deals
    /// damage to a player" reads. A door recording only the life change
    /// would leave every damage trigger blind, and one recording only the
    /// damage would leave every life trigger blind.
    /// Both writers here ask the prevention shields (CR 615.7): damage an
    /// effect deals to a shielded player or permanent is prevented before
    /// anything is lost, marked or journalled, and what the shield does not
    /// cover is dealt. On the old writers the player lost all 3 and the
    /// creature was marked with all 3.
    #[test]
    fn an_effects_damage_meets_the_prevention_shields() {
        let mut state = state();
        let source = permanent(&mut state, "Shock");
        let creature = typed(&mut state, me(), "Grizzly Bears", TypeSet::CREATURE);
        state.shields.push(Shield {
            protects: Shielded::Player(me()),
            kind: ShieldKind::Next(2),
            controller: me(),
        });
        let version = state.object(creature).unwrap().version;
        state.shields.push(Shield {
            protects: Shielded::Object(creature, version),
            kind: ShieldKind::Next(1),
            controller: me(),
        });
        let start = life(&state, me());
        let entries = state.journal.len();

        deal_to_player(&mut state, source, me(), 3);
        assert_eq!(life(&state, me()), start - 1, "2 of the 3 prevented");
        assert!(matches!(
            state.journal.entries().last().expect("an entry").event,
            GameEvent::DamageDealt { amount: 1, .. }
        ));

        deal_to_object_with_loyalty(&mut state, creature, 3, source);
        assert_eq!(state.object(creature).unwrap().damage, 2);
        assert!(state.shields.is_empty(), "both used up");

        // Damage a shield prevents in full is never dealt at all.
        state.shields.push(Shield {
            protects: Shielded::Player(me()),
            kind: ShieldKind::Next(5),
            controller: me(),
        });
        let entries_now = state.journal.len();
        deal_to_player(&mut state, source, me(), 3);
        assert_eq!(life(&state, me()), start - 1);
        assert_eq!(state.journal.len(), entries_now, "no event, no life change");
        assert!(entries_now > entries);
    }

    #[test]
    fn damage_to_a_player_is_a_life_change_and_a_damage_event() {
        let mut state = state();
        let source = permanent(&mut state, "Shock");
        let start = life(&state, me());
        let entries = state.journal.len();

        deal_to_player(&mut state, source, me(), 3);

        assert_eq!(life(&state, me()), start - 3);
        assert_eq!(state.journal.len(), entries + 2);
        let recorded = &state.journal.entries()[entries..];
        assert!(matches!(
            recorded[0].event,
            GameEvent::LifeChanged { player, cause: Cause::Effect, .. } if player == me()
        ));
        assert!(
            matches!(
                recorded[1].event,
                GameEvent::DamageDealt {
                    source: Some(src),
                    target: DamageTarget::Player(player),
                    amount: 3,
                    is_combat: false,
                } if src == source && player == me()
            ),
            "the damage names its source: protection, prevention and \
             lifelink are all properties of the source rather than of the \
             number"
        );

        let entries = state.journal.len();
        deal_to_player(&mut state, source, me(), 0);
        deal_to_player(&mut state, source, me(), -2);
        assert_eq!(life(&state, me()), start - 3, "no damage moves no life");
        assert_eq!(state.journal.len(), entries, "and records no event");
    }

    /// Damage to a player who can't lose life (Everybody Lives!) is still
    /// damage dealt, so "whenever a source deals damage" and lifelink both
    /// have something to read. The loss is what doesn't happen: no life
    /// moves, no `LifeChanged` is recorded, and the turn has no loss in it
    /// (#244).
    ///
    /// The effect belongs to the other seat, because "players" is the whole
    /// table and the check used to be keyed on the wrong player.
    #[test]
    fn damage_to_a_player_who_cant_lose_life_is_dealt_and_costs_nothing() {
        let mut state = state();
        let source = permanent(&mut state, "Shock");
        let modifier = Modifier::CantLoseLife {
            who: baylee_cards_dsl::PlayerRel::EachPlayer,
        };
        state.effects.register(ContinuousEffect {
            // `register` assigns the real one.
            id: baylee_core::ids::EffectId::new(0),
            source: None,
            controller: PlayerId::new(1),
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp: 1,
            duration: Duration::UntilEndOfTurn,
            filter: EffectFilter::Dsl(&Filter::Any),
            modifier,
        });
        let start = life(&state, me());
        let entries = state.journal.len();

        deal_to_player(&mut state, source, me(), 3);

        assert_eq!(life(&state, me()), start, "no life moved");
        let recorded = &state.journal.entries()[entries..];
        assert_eq!(recorded.len(), 1, "one event: {recorded:?}");
        assert!(matches!(
            recorded[0].event,
            GameEvent::DamageDealt { amount: 3, .. }
        ));
        assert!(!state.per_turn.life_lost[me().get() as usize]);
        assert!(
            !state.can_pay_life(me(), 1) && state.can_pay_life(me(), 0),
            "nor can life be paid, except none at all (CR 119.8, CR 119.4b)"
        );
    }

    /// "The damage dealt to you this turn" (Simulacrum) is damage and only
    /// damage: what reached the player past the shields (CR 615.1), whether
    /// or not it cost life, and not a payment of life or a gain after it.
    /// The turn's reset starts it again. On the old doors nothing counted it,
    /// and `Amount::DamageDealtToYouThisTurn` reads what this door counts.
    #[test]
    fn the_damage_dealt_to_a_player_this_turn_is_counted_where_it_is_dealt() {
        let mut state = state();
        let source = permanent(&mut state, "Shock");
        let seat = me().get() as usize;
        let dealt = |state: &GameState| {
            crate::eval::amount(
                &baylee_cards_dsl::Amount::DamageDealtToYouThisTurn,
                state,
                me(),
                source,
                None,
            )
        };

        deal_to_player(&mut state, source, me(), 3);
        assert_eq!(state.per_turn.damage_dealt_to[seat], 3);
        assert_eq!(dealt(&state), 3, "the amount reads the tally");
        gain_life(&mut state, me(), 1);
        state.change_life(me(), -2, Cause::Cost);
        assert_eq!(dealt(&state), 3, "a gain and a payment are no damage");

        state.shields.push(Shield {
            protects: Shielded::Player(me()),
            kind: ShieldKind::Next(1),
            controller: me(),
        });
        deal_to_player(&mut state, source, me(), 2);
        assert_eq!(dealt(&state), 4, "what the shield let through");
        state.shields.push(Shield {
            protects: Shielded::Player(me()),
            kind: ShieldKind::Next(5),
            controller: me(),
        });
        deal_to_player(&mut state, source, me(), 2);
        assert_eq!(dealt(&state), 4, "prevented in full, never dealt");
        state.shields.clear(); // three of the five are left

        let modifier = Modifier::CantLoseLife {
            who: baylee_cards_dsl::PlayerRel::EachPlayer,
        };
        state.effects.register(ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: None,
            controller: me(),
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp: 1,
            duration: Duration::UntilEndOfTurn,
            filter: EffectFilter::Dsl(&Filter::Any),
            modifier,
        });
        let before = life(&state, me());
        deal_to_player(&mut state, source, me(), 2);
        assert_eq!(life(&state, me()), before, "no life moved");
        assert_eq!(dealt(&state), 6, "and the damage was still dealt");

        assert_eq!(
            state.per_turn.damage_dealt_to[1], 0,
            "the other seat's is its own"
        );
        state.per_turn.reset();
        assert_eq!(dealt(&state), 0, "a new turn counts from nothing");
    }

    /// A point of damage and a point of life gained back leave the total
    /// where it was and the turn different: "if you didn't lose life this
    /// turn" (Luminarch Ascension) is now false, because damage is life lost
    /// (CR 119.2) and gaining it back does not unlose it.
    ///
    /// The two states have the same total on purpose. A pair whose totals
    /// differed would hash apart through `life` alone and prove nothing
    /// about the history. With the totals equal, the fact has to be held
    /// somewhere `snapshot_hash` reads (#241). It used to be only in the
    /// journal, which the hash does not read.
    #[test]
    fn a_life_lost_and_gained_back_is_still_a_life_lost_this_turn() {
        let mut untouched = state();
        let mut touched = state();
        permanent(&mut untouched, "Shock");
        let source = permanent(&mut touched, "Shock");

        deal_to_player(&mut touched, source, me(), 1);
        gain_life(&mut touched, me(), 1);

        assert_eq!(life(&touched, me()), life(&untouched, me()));
        let seat = me().get() as usize;
        assert!(
            touched.per_turn.life_lost[seat],
            "the damage is a loss of life"
        );
        assert!(!untouched.per_turn.life_lost[seat]);
        assert_ne!(
            touched.snapshot_hash(),
            untouched.snapshot_hash(),
            "the two states answer the Ascension differently, so they are \
             not the same state"
        );
    }

    /// CR 306.8: damage to a planeswalker removes that many loyalty
    /// counters. It is not marked on the permanent — a planeswalker has no
    /// toughness for it to be measured against, and a walker that took
    /// damage *and* kept its loyalty would die to neither rule.
    #[test]
    fn damage_to_a_planeswalker_removes_loyalty_instead_of_marking_damage() {
        let mut state = state();
        let source = permanent(&mut state, "Bolt");
        let walker = permanent(&mut state, "Walker");
        {
            let obj = state.object_mut(walker).expect("just made it");
            obj.base_mut().types = TypeSet::PLANESWALKER;
            obj.counters.set(baylee_cards_dsl::CounterKind::Loyalty, 4);
        }

        deal_to_object_with_loyalty(&mut state, walker, 3, source);
        let obj = state.object(walker).expect("still there");
        assert_eq!(obj.counters.get(baylee_cards_dsl::CounterKind::Loyalty), 1);
        assert_eq!(obj.damage, 0, "and no damage is marked on it");

        // More than it has takes it to nought rather than wrapping: the
        // subtraction is on a u16, and 1 - 5 there is 65532.
        deal_to_object_with_loyalty(&mut state, walker, 5, source);
        assert_eq!(
            state
                .object(walker)
                .expect("still there")
                .counters
                .get(baylee_cards_dsl::CounterKind::Loyalty),
            0
        );
    }

    /// CR 702.2b: deathtouch is a property of the **source** and applies to
    /// any damage it deals, not only combat damage. So the flag is read off
    /// the source at the moment the damage lands and remembered on the
    /// creature that took it — the state-based action that destroys it
    /// (CR 704.5h) runs later and has no way back to the source.
    #[test]
    fn deathtouch_is_read_off_the_source_and_owes_nothing_to_combat() {
        let mut state = state();
        let plain = permanent(&mut state, "Plain Source");
        let deadly = permanent(&mut state, "Deadly Source");
        state
            .object_mut(deadly)
            .expect("just made it")
            .base_mut()
            .keywords = KeywordSet::DEATHTOUCH;
        let bear = typed(&mut state, me(), "Bear", TypeSet::CREATURE);

        deal_to_object_with_loyalty(&mut state, bear, 1, plain);
        let obj = state.object(bear).expect("still there");
        assert_eq!(obj.damage, 1);
        assert!(
            !obj.deathtouched,
            "an ordinary source marks ordinary damage"
        );

        deal_to_object_with_loyalty(&mut state, bear, 1, deadly);
        let obj = state.object(bear).expect("still there");
        assert_eq!(obj.damage, 2, "damage accumulates until cleanup");
        assert!(obj.deathtouched);
        assert!(
            matches!(
                state.journal.entries().last().expect("an entry").event,
                GameEvent::DamageDealt {
                    target: DamageTarget::Object(target),
                    is_combat: false,
                    ..
                } if target == bear
            ),
            "this door is never combat damage — combat has its own"
        );
    }

    /// CR 702.16e: a matching source deals no damage at all. Not zero
    /// damage — *no* damage, so the event is not recorded either and
    /// "whenever this creature is dealt damage" never fires.
    #[test]
    fn protection_stops_the_damage_and_the_event_with_it() {
        let mut state = state();
        let source = permanent(&mut state, "Bolt");
        let bear = typed(&mut state, me(), "Bear", TypeSet::CREATURE);
        let version = state.object(bear).expect("just made it").version;
        let modifier = Modifier::ProtectionFrom(&Filter::ControlledByYou);
        state.effects.register(ContinuousEffect {
            // `register` assigns the real one.
            id: baylee_core::ids::EffectId::new(0),
            source: Some(bear),
            controller: me(),
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp: 1,
            duration: Duration::WhileSourceOnBattlefield,
            filter: EffectFilter::ObjectIs(bear, version),
            modifier,
        });
        let entries = state.journal.len();

        deal_to_object_with_loyalty(&mut state, bear, 3, source);

        let obj = state.object(bear).expect("still there");
        assert_eq!(obj.damage, 0);
        assert!(!obj.deathtouched);
        assert_eq!(
            state.journal.len(),
            entries,
            "no damage was dealt, so nothing happened that a trigger could see"
        );

        // The other branch of the same call, so a green run cannot mean the
        // damage failed to land for some reason of its own: an identical
        // creature without the effect takes it.
        let unprotected = typed(&mut state, me(), "Other Bear", TypeSet::CREATURE);
        deal_to_object_with_loyalty(&mut state, unprotected, 3, source);
        assert_eq!(state.object(unprotected).expect("still there").damage, 3);
        assert_eq!(state.journal.len(), entries + 1);
    }

    /// Maze of Ith's two modifiers prevent combat damage only ("Prevent
    /// all combat damage that would be dealt to and dealt by that
    /// creature"), as Kor Haven's, the other card that carries one, does.
    /// Combat's doors ask them; an effect's damage is dealt.
    #[test]
    fn maze_of_ith_s_modifiers_leave_an_effect_s_damage_alone() {
        let mut state = state();
        let source = permanent(&mut state, "Bolt");
        let bear = typed(&mut state, me(), "Bear", TypeSet::CREATURE);
        for (on, modifier) in [
            (bear, Modifier::PreventDamageToIt),
            (source, Modifier::PreventDamageFromIt),
        ] {
            let version = state.object(on).expect("just made it").version;
            state.effects.register(ContinuousEffect {
                // `register` assigns the real one.
                id: baylee_core::ids::EffectId::new(0),
                source: Some(on),
                controller: me(),
                origin: crate::effects::EffectOrigin::Resolution,
                layer: modifier.layer(),
                timestamp: 1,
                duration: Duration::UntilEndOfTurn,
                filter: EffectFilter::ObjectIs(on, version),
                modifier,
            });
        }

        deal_to_object_with_loyalty(&mut state, bear, 3, source);
        assert_eq!(
            state.object(bear).expect("still there").damage,
            3,
            "neither modifier stops an effect's damage to the creature"
        );
        let before = life(&state, me());
        deal_to_player(&mut state, source, me(), 2);
        assert_eq!(
            life(&state, me()),
            before - 2,
            "nor the creature's damage to a player"
        );
    }

    /// A permanent of `types` on `seat`'s side, and nothing else about it.
    fn typed(state: &mut GameState, seat: PlayerId, name: &str, types: TypeSet) -> ObjectId {
        let name = state.names.intern(name);
        let id = state.create_bare(seat, ObjectKind::Permanent, name, ZoneLocation::Battlefield);
        state.object_mut(id).expect("just made it").base_mut().types = types;
        id
    }

    /// A resolution of `source`, controlled by seat 0, targeting nothing.
    fn untargeted(source: ObjectId) -> Resolution {
        Resolution {
            source,
            on_stack: source,
            controller: me(),
            effects: vec![],
            pc: 0,
            targets: SmallVec::new(),
            second_targets: SmallVec::new(),
            x: None,
            chosen_player: None,
            target_lki: None,
            subject: crate::resolve::SubjectContext::default(),
            text: crate::text_changes::TextChangeMap::IDENTITY,
            event_mana: None,
            retarget_left: None,
            loot: None,
            draw_watch: None,
            target_players: baylee_core::ids::SeatSet::new(),
            event_object: None,
            awaiting: None,
            targeted: false,
            mana_ability: false,
            countered_source: None,
            this_way_from: None,
            coin_stake: None,
        }
    }

    #[test]
    fn half_life_reads_each_current_total_without_signed_overflow() {
        for (before, expected) in [
            (i32::MIN, i32::MIN),
            (-1, -1),
            (0, 0),
            (1, 0),
            (21, 10),
            (i32::MAX, i32::MAX / 2),
        ] {
            let mut state = state();
            let source = permanent(&mut state, "Life fixture");
            state.players[0].life = before;
            let mut res = untargeted(source);
            assert!(
                exec(
                    &mut state,
                    &mut res,
                    Effect::LoseHalfLife {
                        player: PlayerRel::OwnerOfSource
                    }
                )
                .is_none()
            );
            assert_eq!(state.players[0].life, expected);
        }
    }

    #[test]
    fn capped_gain_reprojects_toughness_after_damage_prevention_changes_counters() {
        use baylee_cards_dsl::CounterKind;

        let mut state = state();
        let source = permanent(&mut state, "Capped damage source");
        let target = typed(&mut state, me(), "Counter body", TypeSet::CREATURE);
        let obj = state.object_mut(target).unwrap();
        obj.base_mut().power = Some(0);
        obj.base_mut().toughness = Some(0);
        obj.counters.set(CounterKind::P1P1, 3);
        let modifier = Modifier::CountersPreventDamage(CounterKind::P1P1);
        state.effects.register(ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(target),
            controller: me(),
            origin: crate::effects::EffectOrigin::Static,
            layer: modifier.layer(),
            timestamp: 1,
            duration: Duration::WhileSourceOnBattlefield,
            filter: EffectFilter::Dsl(&Filter::This),
            modifier,
        });
        state.refresh_characteristics();
        assert_eq!(
            state.object(target).unwrap().characteristics().toughness,
            Some(3)
        );
        let mut res = untargeted(source);
        res.targets.push(target);
        res.targeted = true;
        let before = life(&state, me());
        assert!(
            exec(
                &mut state,
                &mut res,
                Effect::DealDamageWithCappedLifeGain {
                    amount: Amount::Fixed(4),
                },
            )
            .is_none()
        );
        let body = state.object(target).unwrap();
        assert_eq!(body.damage, 1, "the unprevented damage was dealt");
        assert_eq!(body.characteristics().toughness, Some(0));
        assert_eq!(
            body.zone,
            crate::zone::Zone::Battlefield,
            "no mid-effect SBA"
        );
        assert_eq!(
            life(&state, me()),
            before,
            "current zero toughness caps gain"
        );
    }

    /// "~ deals 2 damage to each …" over a filter that matches everything:
    /// both sides' creatures are marked, the planeswalker loses loyalty, and
    /// the land, the artifact and the phased-out creature get nothing.
    ///
    /// The filter is `Any` on purpose. A card's filter names its printed
    /// noun, so no card in the pool would ever put a land in front of this
    /// resolver — which is exactly why the type skip needs a test of its own.
    /// The damage commit also restricts marking to creatures; the resolver
    /// must avoid even generating damage events for other permanents. A
    /// phased-out permanent is treated as nonexistent (CR 702.26b).
    #[test]
    fn damage_to_each_reaches_what_can_be_dealt_damage_and_nothing_else() {
        let mut state = state();
        let them = PlayerId::new(1);
        let source = permanent(&mut state, "Sweep");
        let mine = typed(&mut state, me(), "Bear", TypeSet::CREATURE);
        let theirs = typed(&mut state, them, "Ogre", TypeSet::CREATURE);
        let walker = typed(&mut state, them, "Walker", TypeSet::PLANESWALKER);
        state
            .object_mut(walker)
            .expect("just made it")
            .counters
            .set(baylee_cards_dsl::CounterKind::Loyalty, 5);
        let land = typed(&mut state, them, "Land", TypeSet::LAND);
        let relic = typed(&mut state, them, "Relic", TypeSet::ARTIFACT);
        let gone = typed(&mut state, them, "Phased Bear", TypeSet::CREATURE);
        state
            .object_mut(gone)
            .expect("just made it")
            .status
            .insert(crate::object::Status::PHASED_OUT);
        let entries = state.journal.len();

        let mut res = untargeted(source);
        exec(
            &mut state,
            &mut res,
            Effect::DealDamageEach {
                amount: Amount::Fixed(2),
                filter: &Filter::Any,
            },
        );

        let damage = |id: ObjectId| state.object(id).expect("on the battlefield").damage;
        assert_eq!(damage(mine), 2, "the controller's own creature is dealt it");
        assert_eq!(damage(theirs), 2, "and so is the opponent's");
        let walked = state.object(walker).expect("on the battlefield");
        assert_eq!(
            walked.counters.get(baylee_cards_dsl::CounterKind::Loyalty),
            3,
            "a planeswalker loses loyalty (CR 120.3c)"
        );
        assert_eq!(walked.damage, 0, "and has no damage marked");
        assert_eq!(damage(land), 0, "a land is not dealt damage");
        assert_eq!(damage(relic), 0, "nor an artifact");
        assert_eq!(damage(gone), 0, "nor a phased-out creature");

        let dealt: Vec<ObjectId> = state.journal.entries()[entries..]
            .iter()
            .filter_map(|e| match e.event {
                GameEvent::DamageDealt {
                    source: Some(from),
                    target: DamageTarget::Object(to),
                    is_combat: false,
                    ..
                } if from == source => Some(to),
                _ => None,
            })
            .collect();
        assert_eq!(
            dealt,
            vec![mine, theirs, walker],
            "one damage event per recipient, and none for what was skipped"
        );
    }

    /// Among what can be dealt damage, the filter decides: "each creature"
    /// leaves a planeswalker alone, which is Surtland Frostpyre's sentence
    /// and not Dragonback Assault's.
    #[test]
    fn damage_to_each_creature_leaves_a_planeswalker_alone() {
        let mut state = state();
        let source = permanent(&mut state, "Sweep");
        let bear = typed(&mut state, me(), "Bear", TypeSet::CREATURE);
        let walker = typed(&mut state, me(), "Walker", TypeSet::PLANESWALKER);
        state
            .object_mut(walker)
            .expect("just made it")
            .counters
            .set(baylee_cards_dsl::CounterKind::Loyalty, 5);

        let mut res = untargeted(source);
        exec(
            &mut state,
            &mut res,
            Effect::damage_each(2, &Filter::CREATURE),
        );

        assert_eq!(state.object(bear).expect("there").damage, 2);
        assert_eq!(
            state
                .object(walker)
                .expect("there")
                .counters
                .get(baylee_cards_dsl::CounterKind::Loyalty),
            5
        );
    }
}
