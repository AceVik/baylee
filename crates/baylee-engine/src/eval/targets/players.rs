//! Player target choices and the players recorded on a stack object.

use crate::eval::players_for_source;
use crate::object::GameObject;
use crate::state::GameState;
use baylee_cards_dsl::{PlayerRel, PlayerTest, TargetSpec};
use baylee_core::ids::PlayerId;

fn effect_players(
    effect: &crate::effects::ContinuousEffect,
    who: PlayerRel,
    state: &GameState,
) -> Vec<PlayerId> {
    if let Some(seats) = effect.filter.seats() {
        return seats.iter().filter(|&p| !state.has_left(p)).collect();
    }
    players_for_source(who, state, effect.controller, effect.source).unwrap_or_default()
}

/// All player-targeting protection, collected in one pass over the effects.
struct PlayerProtection<'a> {
    specific: Vec<&'a crate::effects::ContinuousEffect>,
    hexproof_from: Vec<&'a crate::effects::ContinuousEffect>,
    hexproof: baylee_core::ids::SeatSet,
    shroud: baylee_core::ids::SeatSet,
    everything: baylee_core::ids::SeatSet,
    ignores_hexproof: bool,
}

impl<'a> PlayerProtection<'a> {
    fn collect(state: &'a GameState, you: PlayerId) -> Self {
        let mut protection = Self {
            specific: Vec::new(),
            hexproof_from: Vec::new(),
            hexproof: baylee_core::ids::SeatSet::new(),
            shroud: baylee_core::ids::SeatSet::new(),
            everything: baylee_core::ids::SeatSet::new(),
            ignores_hexproof: false,
        };
        for effect in state.effects.iter() {
            if !crate::effects::source_is_present(state, effect) {
                continue;
            }
            match effect.modifier {
                baylee_cards_dsl::Modifier::PlayerProtectionFrom { .. } => {
                    protection.specific.push(effect);
                }
                baylee_cards_dsl::Modifier::PlayerHexproofFrom { .. } => {
                    protection.hexproof_from.push(effect);
                }
                baylee_cards_dsl::Modifier::PlayerProtectionFromEverything { who } => {
                    for player in effect_players(effect, who, state) {
                        protection.everything.insert(player);
                    }
                }
                baylee_cards_dsl::Modifier::PlayerProtectionFromOpponents { who } => {
                    for player in effect_players(effect, who, state) {
                        if state.is_opponent(player, you) {
                            protection.everything.insert(player);
                        }
                    }
                }
                baylee_cards_dsl::Modifier::PlayerHexproof { who } => {
                    for player in effect_players(effect, who, state) {
                        protection.hexproof.insert(player);
                    }
                }
                baylee_cards_dsl::Modifier::PlayerShroud { who } => {
                    for player in effect_players(effect, who, state) {
                        protection.shroud.insert(player);
                    }
                }
                baylee_cards_dsl::Modifier::IgnoreOpponentsHexproof
                | baylee_cards_dsl::Modifier::IgnoreOpponentsHexproofMatching {
                    players: true,
                    ..
                } if effect.controller == you => {
                    protection.ignores_hexproof = true;
                }
                _ => {}
            }
        }
        protection
    }
}

/// The players a spell or ability may target.
///
/// A player is untargetable only through an effect, never through a
/// characteristic — there is nothing on a player for a `Filter` to match —
/// so this is a list, not a filtered enumeration like the object half.
/// `Player(You)` here is an explicit target requirement; implicit self-effects
/// resolve their relation directly and never ask this targeting enumerator.
#[must_use]
pub fn target_player_options(state: &GameState, spec: &TargetSpec, you: PlayerId) -> Vec<PlayerId> {
    target_player_options_from(
        state,
        spec,
        you,
        crate::eval::live_context(state, baylee_core::ids::ObjectId::NO_SOURCE),
    )
}

/// Source-aware player targets. Protection from a quality is asked of the
/// actual spell or ability source, with the granting permanent as `this`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn target_player_options_from(
    state: &GameState,
    spec: &TargetSpec,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
) -> Vec<PlayerId> {
    player_options_of(state, spec, you, context, None)
}

/// Whether `test` is true of `player`, for an effect of `source`.
pub(crate) fn player_test_holds(
    state: &GameState,
    test: PlayerTest,
    player: PlayerId,
    you: PlayerId,
    source: Option<baylee_core::ids::DamageSourceRef>,
) -> bool {
    match test {
        PlayerTest::OtherThan(rel) => {
            crate::eval::players_for_source(rel, state, you, source.map(|s| s.object))
                .is_some_and(|excluded| !excluded.contains(&player))
        }
        PlayerTest::OtherThanPlayer(excluded) => player != excluded,
        PlayerTest::LostLifeThisTurn => state.per_turn.life_lost[usize::from(player.get())],
        PlayerTest::DealtDamageBySource { combat } => source.is_some_and(|source| {
            state.per_turn.damage_log.iter().any(|dealt| {
                dealt.source == source
                    && dealt.to == crate::event::DamageTarget::Player(player)
                    && (dealt.combat || !combat)
            })
        }),
    }
}

/// [`target_player_options_from`] for a source that may have left: `source` is
/// the object an ability on the stack came from (CR 113.7a), and without one
/// the source is the object as it is.
#[allow(clippy::too_many_lines)]
pub(super) fn player_options_of(
    state: &GameState,
    spec: &TargetSpec,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
    source: Option<baylee_core::ids::DamageSourceRef>,
) -> Vec<PlayerId> {
    if !matches!(
        spec,
        TargetSpec::AnyTarget
            | TargetSpec::Player(PlayerRel::You)
            | TargetSpec::AnyPlayer
            | TargetSpec::AnyOpponent
            | TargetSpec::PlayerWhoAttackedThisTurn
            | TargetSpec::ActiveOpponent
            | TargetSpec::AnyTeammate
            | TargetSpec::PlayerWho(_)
            | TargetSpec::OpponentWithMoreThanActivePlayer(_)
            | TargetSpec::OpponentWithMoreThanPlayer(..)
            | TargetSpec::OpponentOrObject(_)
            | TargetSpec::PlayerOrObject(_)
    ) {
        return Vec::new();
    }
    // Only the bound form can compare with the player whose step triggered
    // the ability, rather than accidentally with its controller.
    if matches!(spec, TargetSpec::OpponentWithMoreThanActivePlayer(_)) {
        return Vec::new();
    }
    let comparison = match spec {
        TargetSpec::OpponentWithMoreThanPlayer(filter, player) => Some((
            filter,
            *player,
            crate::eval::count_controlled_by(state, *player, you, filter, context),
        )),
        _ => None,
    };
    let opponents_only = matches!(
        spec,
        TargetSpec::AnyOpponent | TargetSpec::ActiveOpponent | TargetSpec::OpponentOrObject(_)
    );
    let active_only = matches!(spec, TargetSpec::ActiveOpponent);
    let self_only = matches!(spec, TargetSpec::Player(PlayerRel::You));
    let attacked_only = matches!(spec, TargetSpec::PlayerWhoAttackedThisTurn);
    let source = source.or_else(|| state.source_identity(context.source));
    // Build the small seat sets once instead of rescanning all effects for
    // each potential player target.
    let protection = PlayerProtection::collect(state, you);
    state
        .players
        .iter()
        .filter(|p| {
            if p.has_lost()
                || !state.in_range(you, p.id)
                || (matches!(spec, TargetSpec::AnyTeammate)
                    && (p.id == you || state.side_of(p.id) != state.side_of(you)))
                || state.truce(you, p.id)
                || protection.everything.contains(p.id)
                || (self_only && p.id != you)
            {
                return false;
            }
            // Shroud stops every chooser, that player included (CR 702.18a).
            if protection.shroud.contains(p.id) {
                return false;
            }
            // "Target opponent" is a choice over a smaller set, not a
            // different kind of choice (CR 115.1) — and the set is the
            // opponents, so a teammate is out of it as surely as you are.
            if opponents_only && !state.is_opponent(p.id, you)
                || active_only && !state.can_name_active(p.id)
            {
                return false;
            }
            if comparison.is_some_and(|(filter, reference, reference_count)| {
                !state.is_opponent(p.id, reference)
                    || crate::eval::count_controlled_by(state, p.id, you, filter, context)
                        <= reference_count
            }) {
                return false;
            }
            if attacked_only
                && !state
                    .per_turn
                    .attacked
                    .iter()
                    .any(|&(_, _, who)| who == p.id)
            {
                return false;
            }
            if let TargetSpec::PlayerWho(test) = spec
                && !player_test_holds(state, *test, p.id, you, source)
            {
                return false;
            }
            if protection.specific.iter().any(|effect| {
                let baylee_cards_dsl::Modifier::PlayerProtectionFrom { who, from } =
                    effect.modifier
                else {
                    unreachable!("collected by modifier above");
                };
                effect_players(effect, who, state).contains(&p.id)
                    && state.object(context.source).is_some_and(|source| {
                        crate::eval::matches_with_context(
                            from,
                            state,
                            source,
                            effect.controller,
                            crate::text_changes::RuleContext {
                                source: effect.source.unwrap_or(context.source),
                                text: state.effect_text(effect),
                                resolved_name: context.resolved_name,
                                resolved_subtype: context.resolved_subtype,
                                reference: context.reference,
                                event_mana_value: None,
                                event_amount: None,
                            },
                        )
                    })
            }) {
                return false;
            }
            // Player hexproof also stops only opponents (CR 702.11c).
            let cond_hexproof = protection.hexproof_from.iter().any(|effect| {
                let baylee_cards_dsl::Modifier::PlayerHexproofFrom { who, from } = effect.modifier
                else {
                    unreachable!("collected by modifier above");
                };
                effect_players(effect, who, state).contains(&p.id)
                    && state.object(context.source).is_some_and(|source| {
                        crate::eval::matches_with_context(
                            from,
                            state,
                            source,
                            effect.controller,
                            crate::text_changes::RuleContext {
                                source: effect.source.unwrap_or(context.source),
                                text: state.effect_text(effect),
                                resolved_name: context.resolved_name,
                                resolved_subtype: context.resolved_subtype,
                                reference: context.reference,
                                event_mana_value: None,
                                event_amount: None,
                            },
                        )
                    })
            });
            !state.is_opponent(p.id, you)
                || protection.ignores_hexproof
                || (!protection.hexproof.contains(p.id) && !cond_hexproof)
        })
        .map(|p| p.id)
        .collect()
}

/// Whether `spec` can only ever name players: "target player", "target
/// opponent".
#[must_use]
pub(crate) const fn names_only_players(spec: &TargetSpec) -> bool {
    matches!(
        spec,
        TargetSpec::AnyPlayer
            | TargetSpec::AnyOpponent
            | TargetSpec::AnyTeammate
            | TargetSpec::PlayerWho(_)
    )
}

/// Whether a requirement within these bounds is "target player" and one
/// player exactly, which is asked as `Pending::ChoosePlayer`.
///
/// Any other number of them ("up to one", "two", "any number of target
/// players") is asked the way every other target is, with its bounds, and
/// its players are kept in `target_players`.
#[must_use]
pub(crate) const fn asks_for_one_player(spec: &TargetSpec, bounds: (u32, u32)) -> bool {
    names_only_players(spec) && matches!(bounds, (1, 1))
}

/// Every player the first instance of "target" of `obj` named, read off
/// the requirement the object carries: `target_players`, and
/// `chosen_player` where that requirement can name a player
/// ([`targeted_players`]).
///
/// For what is shown of a stack object. A "target player" spell or loyalty
/// ability is answered with `ChoosePlayer`, which the engine keeps in
/// `chosen_player` only, and the view and the log read `target_players`:
/// Ashiok, Dream Render's −1 stood on the stack aimed at nobody (a report
/// of 30.10.2026). The rules already read both, through `targeted_players`.
#[must_use]
pub fn first_target_players(obj: &GameObject) -> baylee_core::ids::SeatSet {
    let mut players = obj.target_players;
    if let Some(req) = obj.target_req() {
        for player in targeted_players(obj, &req.spec).iter() {
            players.insert(player);
        }
    }
    players
}

/// The players a spell or ability on the stack chose for its first instance
/// of "target" under `spec`.
///
/// They ride in two fields. `target_players` is the set "any target" named,
/// and `chosen_player` is the one seat a player target named, but it is also
/// written by choices that are not targets at all. So the second is read
/// only for specs that can explicitly name a player, which is exactly the
/// set [`target_player_options`] answers for: folding it in for any other
/// spec would put a chosen player in front of an enumeration that never
/// offered them.
#[must_use]
pub fn targeted_players(obj: &GameObject, spec: &TargetSpec) -> baylee_core::ids::SeatSet {
    let mut players = baylee_core::ids::SeatSet::new();
    if matches!(
        spec,
        TargetSpec::AnyTarget
            | TargetSpec::Player(PlayerRel::You)
            | TargetSpec::AnyPlayer
            | TargetSpec::AnyOpponent
            | TargetSpec::PlayerWhoAttackedThisTurn
            | TargetSpec::ActiveOpponent
            | TargetSpec::AnyTeammate
            | TargetSpec::PlayerWho(_)
            | TargetSpec::OpponentWithMoreThanActivePlayer(_)
            | TargetSpec::OpponentWithMoreThanPlayer(..)
            | TargetSpec::OpponentOrObject(_)
            | TargetSpec::PlayerOrObject(_)
    ) {
        players = obj.target_players;
        if let Some(player) = obj.chosen_player {
            players.insert(player);
        }
    }
    players
}
