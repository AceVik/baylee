//! Which players a relation names, and who controls or defends against a source.

use super::last_defender;
use crate::state::GameState;
use baylee_cards_dsl::PlayerRel;
use baylee_core::ids::{ObjectId, PlayerId};

/// Who controls the permanent `source` is attached to: "enchanted land's
/// controller", which need not be the Aura's own (CR 303.4e). `None` when the
/// source is gone or attached to nothing, or its host has left the game's
/// players.
#[must_use]
pub fn controller_of_attached(state: &GameState, source: ObjectId) -> Option<PlayerId> {
    let host = state.object(source)?.attached_to?;
    let seat = state.object(host)?.controller;
    (!state.has_left(seat)).then_some(seat)
}

/// Who `source` enchants when attached to a player ("enchanted player" on
/// Curses and player-attached Auras, CR 303.4b, CR 303.4m). `None` when the
/// source is gone, not attached to a player, or that player has left the game.
#[must_use]
pub fn enchanted_player(state: &GameState, source: ObjectId) -> Option<PlayerId> {
    let seat = state.object(source)?.attached_player()?;
    (!state.has_left(seat)).then_some(seat)
}

/// Resolves a relative player reference with optional `source` context,
/// answering `EnchantedPlayer`, `ControllerOfAttached`, and `OwnerOfSource`
/// alongside all state-only relations.
#[must_use]
#[allow(clippy::too_many_lines)] // One arm per relation.
pub fn players_for_source(
    rel: PlayerRel,
    state: &GameState,
    you: PlayerId,
    source: Option<ObjectId>,
) -> Option<Vec<PlayerId>> {
    match rel {
        PlayerRel::EnchantedPlayer => Some(
            source
                .and_then(|s| enchanted_player(state, s))
                .into_iter()
                .collect(),
        ),
        PlayerRel::ControllerOfAttached => Some(
            source
                .and_then(|s| controller_of_attached(state, s))
                .into_iter()
                .collect(),
        ),
        PlayerRel::OwnerOfSource => Some(
            source
                .and_then(|s| state.object_or_departed(s))
                .map(|o| o.owner)
                .filter(|p| !state.has_left(*p))
                .into_iter()
                .collect(),
        ),
        PlayerRel::RememberedController => Some(
            state
                .resolution_remembered
                .as_ref()
                .filter(|(s, _)| source == Some(*s))
                .map_or_else(Vec::new, |(_, list)| {
                    crate::resolve::remembered_controllers(state, Some(list))
                }),
        ),
        PlayerRel::RememberedOwner => Some(
            state
                .resolution_remembered
                .as_ref()
                .filter(|(s, _)| source == Some(*s))
                .map_or_else(Vec::new, |(_, list)| {
                    crate::resolve::remembered_owners(state, Some(list))
                }),
        ),
        PlayerRel::RememberedPlayer => Some(
            state
                .resolution_remembered_players
                .as_ref()
                .filter(|(s, _)| source == Some(*s))
                .map_or_else(Vec::new, |(_, seats)| {
                    crate::resolve::remembered_players_live(state, seats)
                }),
        ),
        PlayerRel::RememberedOpponent => Some(
            state
                .resolution_remembered_players
                .as_ref()
                .filter(|(s, _)| source == Some(*s))
                .map_or_else(Vec::new, |(_, seats)| {
                    crate::resolve::remembered_opponents(state, seats, you)
                }),
        ),
        // An open memory that names nobody still leaves everybody out of it;
        // outside of one the question has no answer.
        PlayerRel::UnrememberedPlayer => Some(
            state
                .resolution_remembered
                .as_ref()
                .filter(|(s, _)| source == Some(*s))
                .map_or_else(Vec::new, |_| {
                    let seats = state
                        .resolution_remembered_players
                        .as_ref()
                        .map_or(&[][..], |(_, seats)| seats);
                    crate::resolve::unremembered_players(state, seats)
                }),
        ),
        PlayerRel::GiftRecipient => Some(
            source
                .and_then(|s| state.object_or_departed(s))
                .and_then(|o| {
                    o.riders.iter().find_map(|r| match r {
                        crate::object::Rider::GiftPromisedTo(p) => Some(*p),
                        _ => None,
                    })
                })
                .filter(|p| !state.has_left(*p))
                .into_iter()
                .collect(),
        ),
        PlayerRel::ChosenBySource => Some(
            source
                .and_then(|s| {
                    state
                        .source_identity(s)
                        .and_then(|reference| state.entries.evaluating_player(reference))
                        .or_else(|| {
                            state
                                .object(s)
                                .and_then(crate::object::GameObject::chosen_opponent_for_rules)
                                .or_else(|| {
                                    state.damage_source(s, None).and_then(
                                        crate::object::GameObject::chosen_opponent_for_rules,
                                    )
                                })
                        })
                })
                .filter(|p| !state.has_left(*p))
                .into_iter()
                .collect(),
        ),
        PlayerRel::SecondChosenBySource => Some(
            source
                .and_then(|s| {
                    state
                        .object(s)
                        .and_then(crate::object::GameObject::second_chosen_player)
                        .or_else(|| {
                            state
                                .damage_source(s, None)
                                .and_then(crate::object::GameObject::second_chosen_player)
                        })
                })
                .filter(|p| !state.has_left(*p))
                .into_iter()
                .collect(),
        ),
        other => players(other, state, you),
    }
}

/// Resolves a relative player reference to concrete players — or `None` for
/// relations the game state alone cannot answer.
///
/// `Chosen` is the player a spell or ability targeted and `ControllerOfTarget`
/// is read off its first object target, so both need the *resolution's* own
/// context and only [`crate::resolve::players_of`] has it. The `None` is the
/// whole point of the signature: this used to answer `vec![]` there, which
/// reads exactly like "no seats matched" and is what shipped Abraded Bluffs
/// as a land that deals no damage, Twining Twins' ward as a keyword that never
/// asks for its tax, Path to Exile without its ramp and Bojuka Bog as a swamp.
/// A caller that has a `Resolution` must not be able to swallow that silently.
#[must_use]
#[allow(clippy::too_many_lines)] // One arm per relation.
pub fn players(rel: PlayerRel, state: &GameState, you: PlayerId) -> Option<Vec<PlayerId>> {
    Some(match rel {
        PlayerRel::You => vec![you],
        PlayerRel::EachPlayer | PlayerRel::EachOtherPlayer if state.two_headed_giant() => {
            let mut players = super::living_players_in_turn_order(state);
            if rel == PlayerRel::EachOtherPlayer {
                players.retain(|p| *p != you);
            }
            players
        }
        PlayerRel::Opponent | PlayerRel::EachOpponent => state
            .players
            .iter()
            .filter(|p| state.is_opponent(p.id, you) && !p.has_lost())
            .map(|p| p.id)
            .collect(),
        PlayerRel::EachPlayer => state
            .players
            .iter()
            .filter(|p| !p.has_lost())
            .map(|p| p.id)
            .collect(),
        PlayerRel::EachOtherPlayer => state
            .players
            .iter()
            .filter(|p| p.id != you && !p.has_lost())
            .map(|p| p.id)
            .collect(),
        PlayerRel::ActivePlayer => state
            .players
            .iter()
            .filter(|p| p.id == state.active_subject() && !p.has_lost())
            .map(|p| p.id)
            .collect(),
        PlayerRel::NonactivePlayers => state
            .players
            .iter()
            .filter(|p| !state.is_active_player(p.id) && !p.has_lost())
            .map(|p| p.id)
            .collect(),
        PlayerRel::MostLife => most_life(state).into_iter().collect(),
        PlayerRel::HasTheMost(of) => with_the_most(state, of, None).into_iter().collect(),
        PlayerRel::HasTheMostOrTied(of) => with_the_most_or_tied(state, of, None),
        PlayerRel::MostLifeOrTied => {
            let best = state
                .players
                .iter()
                .filter(|p| !p.has_lost())
                .map(|p| p.life)
                .max();
            state
                .players
                .iter()
                .filter(|p| !p.has_lost() && Some(p.life) == best)
                .map(|p| p.id)
                .collect()
        }
        PlayerRel::LeastLifeOrTied => {
            let least = state
                .players
                .iter()
                .filter(|p| !p.has_lost())
                .map(|p| p.life)
                .min();
            state
                .players
                .iter()
                .filter(|p| !p.has_lost() && Some(p.life) == least)
                .map(|p| p.id)
                .collect()
        }
        PlayerRel::ControllerOfTarget
        | PlayerRel::TargetPlayerOrController
        | PlayerRel::SecondTargetPlayerOrController
        | PlayerRel::ControllerOfEvent
        | PlayerRel::Recipient
        | PlayerRel::DefendingPlayer
        | PlayerRel::OwnerOfEvent
        | PlayerRel::OwnerOfTarget
        | PlayerRel::Chosen
        | PlayerRel::DamagedPlayer
        | PlayerRel::EventPlayer
        | PlayerRel::OwnerOfSource
        | PlayerRel::ControllerOfAttached
        | PlayerRel::EnchantedPlayer
        | PlayerRel::GiftRecipient
        | PlayerRel::RememberedController
        | PlayerRel::RememberedOwner
        | PlayerRel::RememberedPlayer
        | PlayerRel::RememberedOpponent
        | PlayerRel::UnrememberedPlayer
        | PlayerRel::FirstTargetPlayerOrController
        | PlayerRel::ThirdTargetPlayerOrController
        | PlayerRel::OtherOpponents
        | PlayerRel::ChosenBySource
        | PlayerRel::SecondChosenBySource
        | PlayerRel::YouAndTargetOpponent => {
            return None;
        }
        PlayerRel::PlayerToYourRight => {
            let n = state.players.len();
            let pos = state.players.iter().position(|p| p.id == you)?;
            (1..n)
                .map(|step| &state.players[(pos + n - step) % n])
                .find(|p| p.id != you && !p.has_lost())
                .map(|p| p.id)
                .into_iter()
                .collect()
        }
    })
}

/// The one player still in the game with more life than each other one
/// ("the player with the most life", Ghazbán Ogre), or `None` on a tie.
#[must_use]
pub fn most_life(state: &GameState) -> Option<PlayerId> {
    let mut alive = state.players.iter().filter(|p| !p.has_lost());
    let first = alive.next()?;
    let (mut best, mut tied) = (first, false);
    for p in alive {
        if p.life > best.life {
            best = p;
            tied = false;
        } else if p.life == best.life {
            tied = true;
        }
    }
    (!tied).then_some(best.id)
}

/// "Defending player" as an ability of `source` means it (CR 508.5): the
/// player `source` is attacking, or the controller of the planeswalker or
/// protector of the battle it is attacking, and once it has been removed
/// from combat, the one it was attacking before
/// ([`crate::combat::CombatState::last_defender_of`]). A source that did
/// not attack this combat names the one opponent of a two-player game
/// during combat (CR 506.2), and nobody at a larger table, where CR 508.5a
/// makes it one specific player that no attack names.
#[must_use]
pub fn defending_player_of(state: &GameState, source: ObjectId, you: PlayerId) -> Option<PlayerId> {
    // Attacking, or attacking earlier this combat and removed since (CR
    // 508.5: "the player that creature was attacking before it was removed
    // from combat").
    if last_defender(state, source).is_some() {
        return crate::combat::historical_defending_player(state, source)
            .filter(|p| !state.has_left(*p));
    }
    if state.turn.phase != crate::turn::Phase::Combat {
        return None;
    }
    let mut opponents = state
        .players
        .iter()
        .filter(|p| state.is_opponent(p.id, you) && !p.has_lost());
    match (opponents.next(), opponents.next()) {
        (Some(only), None) => Some(only.id),
        _ => None,
    }
}

/// The one player still in the game who has more of it than each other one,
/// or `None` on a tie. `words` are those of the ability that asks.
#[must_use]
pub fn with_the_most(
    state: &GameState,
    of: baylee_cards_dsl::MostOf,
    words: Option<crate::text_changes::RuleContext>,
) -> Option<PlayerId> {
    match with_the_most_or_tied(state, of, words).as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// Everybody still in the game who has as much of it as anybody has.
#[must_use]
pub fn with_the_most_or_tied(
    state: &GameState,
    of: baylee_cards_dsl::MostOf,
    words: Option<crate::text_changes::RuleContext>,
) -> Vec<PlayerId> {
    use baylee_cards_dsl::MostOf;
    let has = |player: PlayerId| match of {
        MostOf::CardsInHand => state
            .zones
            .list(crate::zone::ZoneLocation::Hand(player))
            .len(),
        MostOf::Controlled(filter) => state
            .battlefield_seen()
            .filter_map(|id| state.object(id))
            .filter(|object| {
                object.controller == player
                    && match words {
                        Some(words) => {
                            super::matches_with_context(filter, state, object, player, words)
                        }
                        None => super::matches(filter, state, object, player, object.id),
                    }
            })
            .count(),
    };
    let counts: Vec<(usize, PlayerId)> = state
        .players
        .iter()
        .filter(|p| !p.has_lost())
        .map(|p| (has(p.id), p.id))
        .collect();
    let most = counts.iter().map(|(count, _)| *count).max();
    counts
        .into_iter()
        .filter(|(count, _)| Some(*count) == most)
        .map(|(_, player)| player)
        .collect()
}
