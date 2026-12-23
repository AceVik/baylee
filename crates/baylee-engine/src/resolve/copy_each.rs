//! "Copy that spell for each other creature you control that the spell could
//! target. Each copy targets a different one of those creatures"
//! ([`Effect::CopyForEachItCouldTarget`], CR 707.10d), and "choose one of
//! those creatures. Copy that spell. The copy targets the chosen creature"
//! (CR 707.10e).
//!
//! What the spell *could* target is asked of the original and its
//! controller, as last known if it has left the stack by now (CR 608.2h),
//! and for each instance of the word "target" it was announced with: a
//! permanent that is legal for only one of two gets no copy.
//!
//! The copies are put on the stack in the order their controller likes. It
//! is asked as the change of targets every copy is: the next copy would go
//! to the first of those left, and naming another one puts that one next.
//! Naming none is "as they stand" for all that are left, so nobody answers
//! once for every creature of a wide board to keep the usual order.
//!
//! [`Effect::CopyForEachItCouldTarget`]: baylee_cards_dsl::Effect::CopyForEachItCouldTarget

use baylee_cards_dsl::{Filter, PlayerRel, TargetSpec};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::retarget::Aim;
use super::{AwaitingOp, GameState, Pending, Resolution, copying, retarget};
use crate::choice::TargetPrompt;
use crate::eval;
use crate::zone::Zone;

/// The effect's own words.
#[derive(Clone, Copy)]
pub(super) struct Asked {
    pub target: TargetSpec,
    pub controller: PlayerRel,
    pub others: &'static Filter,
    pub players: bool,
    pub not_its_target: bool,
    pub one: bool,
}

/// The copies still to be put on the stack, waiting on their controller.
#[derive(Clone, Debug, Hash)]
pub struct CopyEach {
    /// The spell or ability they are copies of.
    original: DamageSourceRef,
    /// Who controls them.
    copier: PlayerId,
    /// What those put on the stack first are aimed at, in that order.
    placed: Vec<Aim>,
    /// What the rest are aimed at, unless told otherwise in this order.
    left: Vec<Aim>,
    /// For a single copy: what the original is aimed at. Its controller
    /// chooses one of `left`, and the others get none.
    one: Option<Aim>,
}

/// Works out who gets a copy, asks for their order and puts them on the
/// stack.
pub(super) fn start(state: &mut GameState, res: &mut Resolution, asked: &Asked) -> Option<Pending> {
    let copier = super::players_of(asked.controller, state, res.controller, res)
        .into_iter()
        .next()?;
    if state.has_left(copier) {
        return None;
    }
    let original = copying::original_on_stack(state, res, asked.target)?;
    state.capture_source_references();
    let spell = copying::announced(state, original)?;
    let (now_objects, now_players) = retarget::aims_of(&spell);
    let (objects, players) = could_target(state, &spell)?;
    let mut left: Vec<Aim> = objects
        .into_iter()
        .filter(|id| !(asked.not_its_target && now_objects.contains(id)))
        .filter(|&id| {
            state.object(id).is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && eval::matches(asked.others, state, o, copier, res.source)
            })
        })
        .filter_map(|id| state.source_identity(id).map(Aim::Object))
        .collect();
    if asked.players {
        left.extend(
            players
                .into_iter()
                .filter(|p| !(asked.not_its_target && now_players.contains(p)))
                .map(Aim::Player),
        );
    }
    let first = now_objects
        .first()
        .and_then(|&id| state.source_identity(id).map(Aim::Object))
        .or_else(|| now_players.first().map(|&p| Aim::Player(p)));
    let one = if asked.one { Some(first?) } else { None };
    ask(
        state,
        res,
        CopyEach {
            original,
            copier,
            placed: Vec::new(),
            left,
            one,
        },
    )
}

/// Takes the answer about the next copy.
pub(super) fn answer(
    state: &mut GameState,
    res: &mut Resolution,
    mut copies: CopyEach,
    objects: &[ObjectId],
    players: &[PlayerId],
) -> Option<Pending> {
    let pick = objects
        .first()
        .and_then(|&id| state.source_identity(id).map(Aim::Object))
        .or_else(|| players.first().map(|&p| Aim::Player(p)));
    match pick.and_then(|pick| copies.left.iter().position(|aim| *aim == pick)) {
        Some(at) => {
            let next = copies.left.remove(at);
            copies.placed.push(next);
            if copies.one.is_some() {
                copies.left.clear();
            }
        }
        // As they stand; of a single copy, nothing was chosen.
        None if copies.one.is_some() => copies.left.clear(),
        None => copies.placed.append(&mut copies.left),
    }
    ask(state, res, copies)
}

/// Asks while there is something to say, then makes the copies.
fn ask(state: &mut GameState, res: &mut Resolution, mut copies: CopyEach) -> Option<Pending> {
    if copies.left.len() > 1 {
        let of = copies.placed.len() + copies.left.len();
        let (current, offered, min) = match copies.one {
            Some(from) => (from, &copies.left[..], 1),
            None => (copies.left[0], &copies.left[1..], 0),
        };
        let mut options = Vec::new();
        let mut player_options = Vec::new();
        for aim in offered {
            match aim {
                Aim::Object(reference) => options.push(reference.object),
                Aim::Player(player) => player_options.push(*player),
            }
        }
        let reason = TargetPrompt::Retarget {
            current,
            index: u32::try_from(copies.placed.len()).unwrap_or(u32::MAX),
            of: if copies.one.is_some() {
                1
            } else {
                u32::try_from(of).unwrap_or(u32::MAX)
            },
        };
        let player = copies.copier;
        res.awaiting = Some(AwaitingOp::CopyEach(Box::new(copies)));
        return Some(Pending::ChooseTargets {
            player,
            options,
            player_options,
            min,
            max: 1,
            reason,
        });
    }
    copies.placed.append(&mut copies.left);
    make(state, res, &copies);
    None
}

fn make(state: &mut GameState, res: &Resolution, copies: &CopyEach) {
    if state.has_left(copies.copier) {
        return;
    }
    for &aim in &copies.placed {
        // Only a player leaving the game while the question waited takes
        // one away again.
        let there = match aim {
            Aim::Object(reference) => state.source_identity(reference.object) == Some(reference),
            Aim::Player(player) => !state.has_left(player),
        };
        if !there {
            continue;
        }
        let Some(copy) = copying::copy_either(state, copies.original, copies.copier, res.text)
        else {
            return;
        };
        retarget::aim_copy(state, copy, aim);
    }
}

/// What every instance of the word "target" the spell was announced with
/// allows. `None` when it was announced with no target.
fn could_target(
    state: &GameState,
    spell: &crate::object::GameObject,
) -> Option<(Vec<ObjectId>, Vec<PlayerId>)> {
    let mut all: Option<(Vec<ObjectId>, Vec<PlayerId>)> = None;
    for req in retarget::requirements_in_use(spell) {
        let (objects, players) = eval::stack_retarget_options(state, spell, &req.spec);
        all = Some(match all {
            None => (objects, players),
            Some((mut o, mut p)) => {
                o.retain(|id| objects.contains(id));
                p.retain(|id| players.contains(id));
                (o, p)
            }
        });
    }
    all
}

/// The permanents a spell or ability could target, as [`could_target`] has it.
pub(crate) fn permanents_it_could_target(
    state: &GameState,
    spell: DamageSourceRef,
) -> Vec<ObjectId> {
    let Some((mut objects, _)) =
        copying::announced(state, spell).and_then(|spell| could_target(state, &spell))
    else {
        return Vec::new();
    };
    objects.retain(|&id| {
        state
            .object(id)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    });
    objects
}
