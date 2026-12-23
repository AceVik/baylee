//! "You may reselect which player or permanent that creature is attacking"
//! (`Effect::ReselectAttacked`, CR 508.7).
//!
//! The ability's controller chooses, for a creature of any player: an
//! opponent of the creature's controller, a planeswalker such an opponent
//! controls, or a battle one protects (CR 508.7c), whatever would have kept
//! the creature from attacking there (CR 508.7b). Keeping what it attacks is
//! one of the answers, so there is no question before that one.
//!
//! With several creatures the player first says which one is meant, or that
//! no other is, and does so again after each: a bare "which player" would
//! not say about which creature it asks. Then the questions are those of
//! [`super::attacking_tokens`]: which player, left out when there is only
//! one, and which of their permanents instead, none being the player.
//!
//! The creature stays in combat and has not attacked twice; it is still
//! considered to have attacked what it was declared against (CR 508.7a).

use baylee_cards_dsl::ReselectedAttackers;
use baylee_core::ids::{DamageSourceRef, Defender, ObjectId, PlayerId};

use super::{AwaitingOp, Flow, Resolution, subjects};
use crate::choice::{ChoicePrompt, Pending};
use crate::state::GameState;

/// The creatures still to ask about.
#[derive(Clone, Debug, Hash)]
pub struct Reselection {
    /// Attackers not yet picked.
    rest: Vec<DamageSourceRef>,
    /// Whether there was more than one to begin with, so that the player
    /// picks the creature first.
    several: bool,
    /// The creature being asked about.
    current: Option<DamageSourceRef>,
    /// The player chosen for it, before the question about their permanents.
    player: Option<PlayerId>,
    /// "Which player", and no permanent (*Capricopian*).
    players_only: bool,
}

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    creatures: ReselectedAttackers,
    players_only: bool,
) -> Option<Pending> {
    let rest: Vec<DamageSourceRef> = match creatures {
        ReselectedAttackers::Targets => res
            .targets
            .clone()
            .into_iter()
            .filter_map(|id| subjects::target(state, res, id))
            .collect(),
        ReselectedAttackers::This => subjects::source(state, res).into_iter().collect(),
        ReselectedAttackers::All(filter) => {
            let context = res.rule_context();
            state
                .combat
                .attackers()
                .iter()
                .filter(|attacker| {
                    state.object(attacker.creature).is_some_and(|creature| {
                        crate::eval::matches_with_context(
                            filter,
                            state,
                            creature,
                            res.controller,
                            context,
                        )
                    })
                })
                .filter_map(|attacker| state.source_identity(attacker.creature))
                .collect()
        }
    };
    ask(
        state,
        res,
        Reselection {
            several: rest.len() > 1,
            rest,
            current: None,
            player: None,
            players_only,
        },
    )
}

/// The answer to "which creature" or "which of their permanents, if any".
pub(super) fn resume_objects(
    state: &mut GameState,
    res: &mut Resolution,
    mut asked: Reselection,
    chosen: &[ObjectId],
) -> Option<Pending> {
    let Some(creature) = asked.current else {
        let picked = *chosen.first()?;
        let at = asked.rest.iter().position(|r| r.object == picked)?;
        asked.current = Some(asked.rest.remove(at));
        return ask(state, res, asked);
    };
    let defender = match chosen.first() {
        Some(&object) => options(state, creature, false)
            .into_iter()
            .find(|option| permanent(*option) == Some(object)),
        None => asked.player.map(Defender::Player),
    };
    attack(state, creature, defender);
    asked.current = None;
    asked.player = None;
    ask(state, res, asked)
}

/// The answer to "which player".
///
/// # Panics
/// If no such question is suspended.
#[must_use]
pub fn resume_reselected_player(
    state: &mut GameState,
    res: &mut Resolution,
    chosen: PlayerId,
) -> Flow {
    let Some(AwaitingOp::ReselectAttacked(mut asked)) = res.awaiting.take() else {
        panic!("no reselection suspended");
    };
    let since = state.journal.last_seq();
    subjects::begin_resume(state, res);
    asked.player = Some(chosen);
    let flow = if let Some(pending) = ask(state, res, *asked) {
        super::next_choice(state, res, since, pending)
    } else {
        res.pc += 1;
        super::run(state, res)
    };
    subjects::flush(state, res);
    flow
}

fn ask(state: &mut GameState, res: &mut Resolution, mut asked: Reselection) -> Option<Pending> {
    loop {
        let Some(creature) = asked.current else {
            asked
                .rest
                .retain(|creature| options(state, *creature, asked.players_only).len() > 1);
            if asked.rest.is_empty() {
                return None;
            }
            if !asked.several {
                asked.current = asked.rest.pop();
                continue;
            }
            let options = asked.rest.iter().map(|creature| creature.object).collect();
            return Some(wait(res, asked, |player| choose(player, options)));
        };
        let options = options(state, creature, asked.players_only);
        let players: Vec<PlayerId> = options
            .iter()
            .filter_map(|option| match option {
                Defender::Player(player) => Some(*player),
                Defender::Planeswalker(_) | Defender::Battle(_) => None,
            })
            .collect();
        let known = asked.player.or(match players.as_slice() {
            &[only] => Some(only),
            _ => None,
        });
        let Some(player) = known else {
            return Some(wait(res, asked, |player| Pending::ChoosePlayer {
                player,
                options: players,
            }));
        };
        let permanents: Vec<ObjectId> = options
            .iter()
            .filter(|option| crate::combat::blocking_player(state, **option) == Some(player))
            .filter_map(|option| permanent(*option))
            .collect();
        if permanents.is_empty() {
            attack(state, creature, Some(Defender::Player(player)));
            asked.current = None;
            asked.player = None;
            continue;
        }
        asked.player = Some(player);
        return Some(wait(res, asked, |player| choose(player, permanents)));
    }
}

fn wait(
    res: &mut Resolution,
    asked: Reselection,
    question: impl FnOnce(PlayerId) -> Pending,
) -> Pending {
    res.awaiting = Some(AwaitingOp::ReselectAttacked(Box::new(asked)));
    question(res.controller)
}

/// One of `options`, or none.
fn choose(player: PlayerId, options: Vec<ObjectId>) -> Pending {
    Pending::ChooseCards {
        player,
        options,
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    }
}

fn permanent(defender: Defender) -> Option<ObjectId> {
    match defender {
        Defender::Player(_) => None,
        Defender::Planeswalker(id) | Defender::Battle(id) => Some(id),
    }
}

/// What `creature` may be made to attack; nothing once it does not attack.
fn options(state: &GameState, creature: DamageSourceRef, players_only: bool) -> Vec<Defender> {
    if !subjects::on_battlefield(state, creature) || !state.combat.is_attacking(creature.object) {
        return Vec::new();
    }
    let Some(controller) = state.object(creature.object).map(|o| o.controller) else {
        return Vec::new();
    };
    let mut options = crate::combat::defender_options(state, controller);
    if players_only {
        options.retain(|option| matches!(option, Defender::Player(_)));
    }
    options
}

fn attack(state: &mut GameState, creature: DamageSourceRef, defender: Option<Defender>) {
    if let Some(defender) = defender
        && state.combat.defender_of(creature.object) != Some(defender)
    {
        state.combat.reselect(creature.object, defender);
        crate::combat::remember_attack(state, creature.object, defender);
        state.board_state_changed();
    }
}
