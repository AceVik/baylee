//! "Instead it enters tapped and attacking" (Kira Nerys, Firebrand).
//!
//! A replacement of the entry itself, so the creature's controller chooses
//! what it attacks as it enters (CR 508.4) and before it arrives. It never
//! "attacked" (CR 508.3a): it only joins the combat.

use super::{Attempt, Question};
use crate::choice::{ChoicePrompt, Pending, PlayerAction};
use crate::state::GameState;
use baylee_core::ids::{Defender, ObjectId, PlayerId};

/// What a prospective permanent will attack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Attacking {
    /// It only enters.
    #[default]
    No,
    /// It enters attacking; its controller has not chosen what.
    Owed,
    /// This player, or a permanent of theirs still to be asked about.
    Of(PlayerId),
    Chosen(Defender),
}

/// Settles what `entry` attacks, or asks. A single choice is taken without a
/// question; where there is nothing to attack, it only enters (CR 508.4a).
pub(super) fn question(state: &GameState, entry: &mut Attempt) -> Option<(Question, Pending)> {
    let who = match entry.attacking {
        Attacking::No | Attacking::Chosen(_) => return None,
        Attacking::Owed => None,
        Attacking::Of(player) => Some(player),
    };
    let player = entry.controller;
    let options = if crate::resolve::creatures_may_join_combat(state, player) {
        crate::combat::defender_options(state, player)
    } else {
        Vec::new()
    };
    let players: Vec<PlayerId> = options
        .iter()
        .filter_map(|defender| match defender {
            Defender::Player(player) => Some(*player),
            Defender::Planeswalker(_) | Defender::Battle(_) => None,
        })
        .collect();
    let who = match (options.as_slice(), who, players.as_slice()) {
        ([], ..) => {
            entry.attacking = Attacking::No;
            return None;
        }
        ([only], ..) => {
            entry.attacking = Attacking::Chosen(*only);
            return None;
        }
        (_, Some(who), _) | (_, None, &[who]) => who,
        (_, None, _) => {
            return Some((
                Question::AttackPlayer,
                Pending::ChoosePlayer {
                    player,
                    options: players,
                },
            ));
        }
    };
    let permanents: Vec<ObjectId> = options
        .iter()
        .filter_map(|defender| match defender {
            Defender::Planeswalker(id) | Defender::Battle(id)
                if crate::combat::blocking_player(state, *defender) == Some(who) =>
            {
                Some(*id)
            }
            _ => None,
        })
        .collect();
    if permanents.is_empty() {
        entry.attacking = Attacking::Chosen(Defender::Player(who));
        return None;
    }
    entry.attacking = Attacking::Of(who);
    Some((
        Question::AttackPermanent,
        Pending::ChooseCards {
            player,
            options: permanents,
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
    ))
}

/// Takes the answer to [`question`]; `false` for any other question.
pub(super) fn answer(state: &mut GameState, question: &Question, action: &PlayerAction) -> bool {
    let attacking = match (question, action) {
        (Question::AttackPlayer, PlayerAction::ChoosePlayer(player)) => Attacking::Of(*player),
        (Question::AttackPermanent, PlayerAction::ChooseObjects { objects }) => {
            let Some((Attacking::Of(player), controller)) = state
                .entries
                .pending
                .front()
                .map(|e| (e.attacking, e.controller))
            else {
                return false;
            };
            let named = objects.first().and_then(|object| {
                crate::combat::defender_options(state, controller)
                    .into_iter()
                    .find(|defender| {
                        matches!(defender, Defender::Planeswalker(id) | Defender::Battle(id)
                            if id == object)
                    })
            });
            Attacking::Chosen(named.unwrap_or(Defender::Player(player)))
        }
        _ => return false,
    };
    if let Some(entry) = state.entries.pending.front_mut() {
        entry.attacking = attacking;
    }
    true
}

/// The permanent has arrived and joins the combat.
pub(super) fn join(state: &mut GameState, object: ObjectId, attacking: Attacking) {
    let Attacking::Chosen(defender) = attacking else {
        return;
    };
    let already = state
        .combat
        .attackers()
        .iter()
        .any(|attacker| attacker.creature == object);
    if let Some(controller) = state
        .object(object)
        .filter(|_| !already)
        .map(|o| o.controller)
    {
        crate::resolve::finish_enter_attacking(state, controller, object, Some((defender, None)));
    }
}
