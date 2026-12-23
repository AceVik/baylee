//! What a condition asks of the turn so far: which damage was dealt, where
//! cards were played from; and who controls the most of something.

use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;
use baylee_cards_dsl::{DealtTo, Filter, PlayedFrom, PlayerRel, TurnDeed};
use baylee_core::ids::{DamageSourceRef, PlayerId};

/// `Condition::DamageDealtThisTurn`.
pub(super) fn damage_was_dealt(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    by: &Filter,
    to: DealtTo,
    combat: Option<bool>,
    (sources, each): (u8, u8),
) -> bool {
    let this = state.source_identity(context.source);
    let mut found: smallvec::SmallVec<[(DamageSourceRef, u32); 4]> = smallvec::SmallVec::new();
    state.per_turn.damage_log.iter().any(|entry| {
        let counts = entry.amount > 0
            && combat.is_none_or(|combat| combat == entry.combat)
            // An earlier permanent of the same card is not this one
            // (CR 400.7), but a source of its own.
            && (!matches!(by, Filter::This) || Some(entry.source) == this)
            && super::matches_projected_with_context(
                by,
                state,
                &entry.snapshot,
                entry.snapshot.characteristics(),
                you,
                context,
            )
            && was_dealt_to(state, you, context, to, entry);
        if !counts {
            return false;
        }
        match found.iter_mut().find(|(source, _)| *source == entry.source) {
            Some((_, dealt)) => *dealt = dealt.saturating_add(entry.amount),
            None => found.push((entry.source, entry.amount)),
        }
        let enough = found.iter().filter(|(_, dealt)| *dealt >= u32::from(each));
        enough.count() >= usize::from(sources.max(1))
    })
}

fn was_dealt_to(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    to: DealtTo,
    entry: &crate::state::DamageLogEntry,
) -> bool {
    use crate::event::DamageTarget;
    match (to, entry.to) {
        (DealtTo::Anything, _) => true,
        (DealtTo::Player(rel), DamageTarget::Player(player)) => {
            // A player who has left since was dealt it too.
            super::amounts::turn_history_seats(rel, state, you, Some(context.source))
                .is_some_and(|players| players.contains(&player))
        }
        (DealtTo::Permanent(filter), DamageTarget::Object(object)) => state
            .damage_source(object, entry.to_version)
            .is_some_and(|o| super::matches_with_context(filter, state, o, you, context)),
        _ => false,
    }
}

/// How many permanents that match each player still in the game controls.
pub(super) fn controlled_by_each(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
) -> smallvec::SmallVec<[(PlayerId, usize); 4]> {
    let mut counts: smallvec::SmallVec<[(PlayerId, usize); 4]> = state
        .players
        .iter()
        .filter(|player| !state.has_left(player.id))
        .map(|player| (player.id, 0))
        .collect();
    for id in state.battlefield_seen() {
        if let Some(object) = state.object(id)
            && super::matches_with_context(filter, state, object, you, context)
            && let Some((_, count)) = counts
                .iter_mut()
                .find(|(player, _)| *player == object.controller)
        {
            *count += 1;
        }
    }
    counts
}

/// `Condition::ControlsMoreThanEachOther`.
pub(super) fn controls_more_than_each_other(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    who: PlayerRel,
    filter: &Filter,
) -> bool {
    let Some(players) = super::players_for_source(who, state, you, Some(context.source)) else {
        return false;
    };
    let counts = controlled_by_each(state, you, context, filter);
    players.iter().any(|player| {
        counts
            .iter()
            .find(|(other, _)| other == player)
            .is_some_and(|&(_, most)| {
                counts
                    .iter()
                    .all(|(other, count)| other == player || *count < most)
            })
    })
}

/// `Condition::PlayedThisTurnFrom`.
pub(super) fn played_from(state: &GameState, you: PlayerId, from: PlayedFrom) -> bool {
    state
        .per_turn
        .cards_played
        .0
        .items
        .iter()
        .any(|&(player, zone, own)| {
            player == you
                && match from {
                    PlayedFrom::Exile => zone == Zone::Exile,
                    PlayedFrom::AnywhereButYourHand => zone != Zone::Hand || !own,
                }
        })
}

pub(crate) fn is_prime(number: u32) -> bool {
    number >= 2
        && (2..)
            .take_while(|divisor| divisor * divisor <= number)
            .all(|divisor| !number.is_multiple_of(divisor))
}

impl GameState {
    /// `player` plays the land or casts the spell `card` from where it is,
    /// noted where a card asks ([`PlayedFrom`]).
    pub(crate) fn note_played(&mut self, player: PlayerId, zone: Zone, owner: Option<PlayerId>) {
        let played = &mut self.per_turn.cards_played.0;
        if played.tracked {
            played.items.push((player, zone, owner == Some(player)));
        }
    }

    /// Notes what happened to a permanent where a card asks (`Amount::TurnDeeds`).
    pub(crate) fn note_turn_deed(
        &mut self,
        deed: TurnDeed,
        object: DamageSourceRef,
        controller: PlayerId,
    ) {
        let deeds = &mut self.per_turn.turn_deeds.0;
        if deeds.tracked {
            deeds.items.push(crate::state::TurnDeedRecord {
                deed,
                object,
                controller,
                last_turn: false,
            });
        }
    }
}

/// `Amount::TurnDeeds`.
pub(super) fn deeds(state: &GameState, you: PlayerId, context: RuleContext, deed: TurnDeed) -> u32 {
    let this = state.source_identity(context.source);
    let last_turn = deed == TurnDeed::OtherCreatureEnteredLastTurn;
    let records = state.per_turn.turn_deeds.0.items.iter();
    let count = records.filter(|record| {
        record.deed == deed
            && record.last_turn == last_turn
            && match deed {
                TurnDeed::ItRegenerated => Some(record.object) == this,
                TurnDeed::OtherCreatureEnteredLastTurn => {
                    record.controller == you && Some(record.object) != this
                }
                TurnDeed::OpponentsPermanentDealtExcess => {
                    record.controller != you
                        && state.side_of(record.controller) != state.side_of(you)
                }
            }
    });
    u32::try_from(count.count()).unwrap_or(u32::MAX)
}

/// `Amount::TeamLifeGainedThisTurn`.
pub(super) fn team_life_gained(state: &GameState, you: PlayerId) -> u32 {
    state
        .players
        .iter()
        .filter(|player| player.id == you || state.side_of(player.id) == state.side_of(you))
        .filter_map(|player| {
            let gained = &state.per_turn.life_gained_amount;
            gained.get(usize::from(player.id.get())).copied()
        })
        .fold(0_u32, u32::saturating_add)
}
