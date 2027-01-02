//! Changing the targets of a spell or ability on the stack (CR 115.7).
//!
//! Two sentences, two rules:
//!
//! - "Change the target of target spell" ([`Effect::ChangeTarget`], CR
//!   115.7a): each target may move only to **another** legal target, and it
//!   is all of them or none. With no other legal target, the original stays,
//!   even if it is illegal by then.
//! - "You may choose new targets for target spell or ability"
//!   ([`Effect::ChooseNewTargets`], CR 115.7d): any number of the targets
//!   may stay, and a new one must be legal.
//! - "Change **a** target of target spell" ([`Effect::ChangeOneTarget`], CR
//!   115.7b): one of them, the others staying as they are. The player is
//!   asked about each that can change until one does, and about the last of
//!   them without the choice to keep it.
//!
//! "Legal" is the spell's own requirement, asked of the spell's own
//! controller: [`eval::stack_target_options`], the enumeration CR 608.2b's
//! re-check asks too. So a Path to Exile is never turned onto a Plains, and
//! a Lightning Bolt aimed at a face may be turned onto another player.
//!
//! One target is asked about at a time, in the order the spell holds them:
//! objects first, then players. A question offers what that target may
//! become. Its current target is never offered: under 115.7a it is not
//! "another" target, and under 115.7d staying is answered by naming nothing
//! (`min: 0`). Nothing is written until every target has been asked about.
//!
//! "With a single target" restricts the spell chosen
//! (`Filter::WithSingleTarget`, CR 115.9a). Without that restriction,
//! "change the targets" requires a new legal choice for every slot.
//!
//! Each target group is kept distinct, so separate instances of "target"
//! may name the same object. Choices are staged until the complete final set
//! is legal, including swaps between targets within one group.
//!
//! [`Effect::ChangeTarget`]: baylee_cards_dsl::Effect::ChangeTarget
//! [`Effect::ChooseNewTargets`]: baylee_cards_dsl::Effect::ChooseNewTargets
//! [`Effect::ChangeOneTarget`]: baylee_cards_dsl::Effect::ChangeOneTarget

use baylee_cards_dsl::{Filter, TargetReq, TargetSpec};
use baylee_core::ids::{ObjectId, PlayerId, SeatSet};

use super::{AwaitingOp, Resolution};
use crate::choice::{Pending, TargetPrompt};
use crate::eval;
use crate::state::GameState;
use crate::zone::Zone;

mod dependent;
mod paired;
#[cfg(test)]
mod player_tests;
mod related;

pub use crate::choice::TargetRef as Aim;

/// A change of targets waiting on its next answer.
#[derive(Clone, Debug)]
pub struct Retarget {
    /// The spell or ability whose targets change.
    spell: ObjectId,
    /// For [`Effect::ChangeTarget`](baylee_cards_dsl::Effect::ChangeTarget):
    /// what a new target must match beside being legal. `None` is
    /// [`Effect::ChooseNewTargets`](baylee_cards_dsl::Effect::ChooseNewTargets).
    change_to: Option<&'static Filter>,
    /// What the spell targeted when the effect began, in order.
    was: Vec<(u8, Aim)>,
    /// What each of `was` becomes, as far as it has been asked about.
    /// `None` stays.
    now: Vec<Option<Aim>>,
    /// A copy choosing its targets (CR 707.10c) and not a spell changing
    /// them: nothing it holds has been journalled as its target yet, so
    /// every target it ends with becomes one, kept or new.
    copy: bool,
    /// Only players may be chosen as the new target (Reflecting Mirror).
    players_only: bool,
    /// For [`Effect::ChangeOneTarget`](baylee_cards_dsl::Effect::ChangeOneTarget):
    /// what a target must be to be changed, and only one is.
    one: Option<&'static Filter>,
}

/// What it was before `one`, which says something only when it is there: a
/// suspended change of targets keeps the hash every older record has of it.
impl std::hash::Hash for Retarget {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.spell.hash(state);
        self.change_to.hash(state);
        self.was.hash(state);
        self.now.hash(state);
        self.copy.hash(state);
        self.players_only.hash(state);
        if self.one.is_some() {
            self.one.hash(state);
        }
    }
}

/// Starts a change of the first target's targets. `change_to` is `Some` for
/// "change the target" (CR 115.7a) and `None` for "choose new targets" (CR
/// 115.7d).
pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    change_to: Option<&'static Filter>,
) -> Option<Pending> {
    let &spell = res.targets.first()?;
    begin(state, res, spell, change_to, None, false, false)
}

/// Reflecting Mirror: "Change the target of target spell with a single target
/// to another player if that spell's target is you."
pub(super) fn start_player_if_targets_you(
    state: &mut GameState,
    res: &mut Resolution,
) -> Option<Pending> {
    let &spell = res.targets.first()?;
    begin(state, res, spell, Some(&Filter::Any), None, false, true)
}

/// "Change a target of target spell to …" (CR 115.7b), of a target matching
/// `from`. A spell with several targets is left alone where the card says
/// "if it has only one target" (`sole`).
pub(super) fn start_one(
    state: &mut GameState,
    res: &mut Resolution,
    from: &'static Filter,
    to: &'static Filter,
    sole: bool,
) -> Option<Pending> {
    let &spell = res.targets.first()?;
    begin(
        state,
        res,
        spell,
        Some(to),
        Some((from, sole)),
        false,
        false,
    )
}

/// "You may choose new targets for that spell", the one the trigger is about.
pub(super) fn start_event(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let spell = res.event_object?;
    begin(state, res, spell, None, None, false, false)
}

/// "You may choose new targets for the copy" (CR 707.10c): the copy's
/// controller may leave any number of its targets unchanged, even illegal
/// ones, and change the rest to legal ones, which is CR 115.7d's question
/// asked of `copy`. Once it is answered, every target the copy holds is
/// journalled as newly targeted: the copy is a new object, and "becomes the
/// target" sees it arrive with all of them.
pub(super) fn start_copy(
    state: &mut GameState,
    res: &mut Resolution,
    copy: ObjectId,
) -> Option<Pending> {
    if state.object(copy).is_none_or(|o| {
        o.target_req().is_none()
            && o.second_target_req().is_none()
            && o.third_target_req().is_none()
    }) {
        record_new_targets(state, copy, &[], &[]);
        return None;
    }
    begin(state, res, copy, None, None, true, false)
}

/// Finalizes a stack copy whose targets are kept unchanged without offering
/// retargeting (`may_choose_new_targets: false`, CR 707.10).
pub(super) fn keep_copy_targets(state: &mut GameState, copy: ObjectId) {
    record_new_targets(state, copy, &[], &[]);
}

fn begin(
    state: &mut GameState,
    res: &mut Resolution,
    spell: ObjectId,
    change_to: Option<&'static Filter>,
    one: Option<(&'static Filter, bool)>,
    copy: bool,
    players_only: bool,
) -> Option<Pending> {
    state.capture_source_references();
    let state_ref = &*state;
    let obj = state_ref.object(spell).filter(|o| o.zone == Zone::Stack)?;
    let first_players = obj
        .target_req()
        .map_or_else(SeatSet::new, |req| eval::targeted_players(obj, &req.spec));
    let was: Vec<(u8, Aim)> = obj
        .targets
        .iter()
        .enumerate()
        .map(|(index, _)| {
            (
                0,
                Aim::Object(
                    state_ref
                        .recorded_target_reference(
                            spell,
                            false,
                            u32::try_from(index).expect("target slot"),
                        )
                        .expect("announced target"),
                ),
            )
        })
        .chain(first_players.iter().map(|p| (0, Aim::Player(p))))
        .chain(obj.second_targets().iter().enumerate().map(|(index, _)| {
            (
                1,
                Aim::Object(
                    state_ref
                        .recorded_target_reference(
                            spell,
                            true,
                            u32::try_from(index).expect("target slot"),
                        )
                        .expect("announced second target"),
                ),
            )
        }))
        .chain(
            obj.second_target_players()
                .iter()
                .map(|player| (1, Aim::Player(player))),
        )
        .chain(
            obj.extra_target_instances()
                .iter()
                .enumerate()
                .flat_map(|(g, inst)| {
                    let group_u8 = u8::try_from(2 + g).expect("target group");
                    let group_u32 = u32::try_from(g).expect("extra target group");
                    inst.targets
                        .iter()
                        .enumerate()
                        .map(move |(index, _)| {
                            (
                                group_u8,
                                Aim::Object(
                                    state_ref
                                        .recorded_extra_target_reference(
                                            spell,
                                            group_u32,
                                            u32::try_from(index).expect("target slot"),
                                        )
                                        .expect("announced extra target"),
                                ),
                            )
                        })
                        .chain(
                            inst.players
                                .iter()
                                .map(move |player| (group_u8, Aim::Player(player))),
                        )
                }),
        )
        .collect();
    // COMPAT(rules_revision 9): changing all targets used to reject
    // every spell that had more than one.
    let several = one.is_some_and(|(_, sole)| !sole)
        || (state.rules_revision >= 9 && one.is_none() && !players_only);
    if was.is_empty() || (change_to.is_some() && !several && was.len() != 1) {
        return None;
    }
    if players_only && was.first() != Some(&(0, Aim::Player(res.controller))) {
        return None;
    }
    ask(
        state,
        res,
        Retarget {
            spell,
            change_to,
            was,
            now: Vec::new(),
            copy,
            players_only,
            one: one.map(|(from, _)| from),
        },
    )
}

/// A change is staged until all choices are in. After a concession
/// earlier choices may have gone too. Ask from the surviving spell's
/// first slot, or leave all its targets unchanged if that is impossible.
pub(crate) fn refresh_change(state: &mut GameState, res: &mut Resolution) -> Option<super::Flow> {
    let Some(AwaitingOp::NewTargets(mut change)) = res.awaiting.take_if(|op| {
        matches!(op, AwaitingOp::NewTargets(change)
            if change.change_to.is_some() && change.one.is_none() && change.was.len()>1)
    }) else {
        return None;
    };
    change.now.clear();
    if let Some(question) = ask(state, res, *change) {
        return Some(super::Flow::Wait(question));
    }
    super::advance_program(res);
    Some(super::run(state, res))
}

/// Records the answer about one target and asks about the next.
pub(super) fn answer(
    state: &mut GameState,
    res: &mut Resolution,
    mut retarget: Retarget,
    objects: &[ObjectId],
    players: &[PlayerId],
) -> Option<Pending> {
    let pick = objects
        .first()
        .map(|&id| Aim::Object(state.source_identity(id).expect("offered target exists")))
        .or_else(|| players.first().map(|&p| Aim::Player(p)));
    retarget.now.push(pick);
    ask(state, res, retarget)
}

/// Asks about the next target, skipping one under 115.7d that has nothing
/// to become. Writes the change once every target has been asked about.
fn ask(state: &mut GameState, res: &mut Resolution, mut retarget: Retarget) -> Option<Pending> {
    if retarget.one.is_some() {
        return ask_one(state, res, retarget);
    }
    while retarget.now.len() < retarget.was.len() {
        let (options, player_options) = options(state, res, &retarget)?;
        if !options.is_empty() || !player_options.is_empty() {
            let slot = retarget.now.len();
            let keep = retarget.was[slot].1;
            let min =
                u32::from(retarget.change_to.is_some() || !can_finish(state, &retarget, keep));
            let reason = TargetPrompt::Retarget {
                current: keep,
                index: u32::try_from(slot).unwrap_or(u32::MAX),
                of: u32::try_from(retarget.was.len()).unwrap_or(u32::MAX),
            };
            let chooser = if retarget.copy {
                state.object(retarget.spell)?.controller
            } else {
                res.controller
            };
            res.awaiting = Some(AwaitingOp::NewTargets(Box::new(retarget)));
            return Some(Pending::ChooseTargets {
                player: chooser,
                options,
                player_options,
                min,
                max: 1,
                reason,
            });
        }
        if retarget.change_to.is_some() {
            // CR 115.7a: with no other legal target, the original stays,
            // even if it is illegal by then.
            return None;
        }
        retarget.now.push(None);
    }
    write(state, &retarget);
    None
}

/// CR 115.7b: asks about each target that can change until one does. Only
/// the last of them has to, so a spell with one such target asks one
/// question with no way to keep it.
fn ask_one(state: &mut GameState, res: &mut Resolution, mut retarget: Retarget) -> Option<Pending> {
    if retarget.now.iter().any(Option::is_some) {
        retarget.now.resize(retarget.was.len(), None);
        write(state, &retarget);
        return None;
    }
    while retarget.now.len() < retarget.was.len() {
        let (objects, players) = one_options(state, res, &retarget)?;
        let slot = retarget.now.len();
        if objects.is_empty() && players.is_empty() {
            retarget.now.push(None);
            continue;
        }
        let mut later = retarget.clone();
        let mut another = false;
        while !another && later.now.len() + 1 < later.was.len() {
            later.now.push(None);
            let (objects, players) = one_options(state, res, &later)?;
            another = !objects.is_empty() || !players.is_empty();
        }
        let reason = TargetPrompt::Retarget {
            current: retarget.was[slot].1,
            index: u32::try_from(slot).unwrap_or(u32::MAX),
            of: u32::try_from(retarget.was.len()).unwrap_or(u32::MAX),
        };
        res.awaiting = Some(AwaitingOp::NewTargets(Box::new(retarget)));
        return Some(Pending::ChooseTargets {
            player: res.controller,
            options: objects,
            player_options: players,
            min: u32::from(!another),
            max: 1,
            reason,
        });
    }
    None
}

/// What the target being asked about may become while every other target
/// stays: nothing, where it is not one that may be changed.
fn one_options(
    state: &GameState,
    res: &Resolution,
    retarget: &Retarget,
) -> Option<(Vec<ObjectId>, Vec<PlayerId>)> {
    let from = retarget.one?;
    let may_change = match retarget.was[retarget.now.len()].1 {
        Aim::Object(reference) => state
            .object(reference.object)
            .filter(|o| o.version == reference.version)
            .is_some_and(|o| eval::matches(from, state, o, res.controller, res.source)),
        Aim::Player(_) => matches!(from, Filter::Any),
    };
    let (mut objects, mut players) = options(state, res, retarget)?;
    if !may_change {
        return Some((Vec::new(), Vec::new()));
    }
    objects.retain(|&id| {
        state
            .source_identity(id)
            .is_some_and(|reference| others_may_stay(state, retarget, Aim::Object(reference)))
    });
    players.retain(|&player| others_may_stay(state, retarget, Aim::Player(player)));
    Some((objects, players))
}

/// Whether every target after the one asked about is still legal beside
/// `candidate` as it stands (CR 115.7e). [`can_finish`] looked at those
/// before it, and at what those after it could become.
fn others_may_stay(state: &GameState, retarget: &Retarget, candidate: Aim) -> bool {
    let Some(obj) = state.object(retarget.spell) else {
        return false;
    };
    let slot = retarget.now.len();
    let group = retarget.was[slot].0;
    let mut after = retarget.clone();
    after.now.push(Some(candidate));
    retarget.was[slot + 1..].iter().all(|&(other, original)| {
        let Some(req) = dependent::requirement(state, obj, &after, other, None) else {
            return false;
        };
        let apart = if other == group {
            !conflict(state, &req, candidate, original)
        } else {
            req.constraint()
                != Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups)
                || candidate != original
        };
        let stays = apart && dependent::may_keep(state, obj, &after, other, original);
        after.now.push(None);
        stays
    })
}

/// Whether two targets of one instance of the word can't stand beside each
/// other.
fn conflict(state: &GameState, req: &TargetReq, left: Aim, right: Aim) -> bool {
    let value = |aim: Aim| match aim {
        Aim::Object(reference) => state
            .object(reference.object)
            .map(|object| object.characteristics().mana_value()),
        Aim::Player(_) => None,
    };
    let group_of = |aim: Aim| match aim {
        Aim::Object(reference) => eval::same_controller_group(state, reference.object),
        Aim::Player(_) => None,
    };
    left == right
        || (req.distinct_mana_values && value(left).is_some_and(|mana| value(right) == Some(mana)))
        || (req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController)
            && group_of(left).is_some_and(|g| group_of(right).is_some_and(|h| g != h)))
}

/// What the target being asked about may become. `None` when the spell has
/// left the stack, which ends the change with nothing written.
fn options(
    state: &GameState,
    res: &Resolution,
    retarget: &Retarget,
) -> Option<(Vec<ObjectId>, Vec<PlayerId>)> {
    let slot = retarget.now.len();
    let obj = state
        .object(retarget.spell)
        .filter(|o| o.zone == Zone::Stack)?;
    let req = dependent::requirement(state, obj, retarget, retarget.was[slot].0, None)?;
    let (mut objects, mut players) = eval::stack_retarget_options(state, obj, &req.spec);
    state.restrict_choices(res.controller, &mut objects, &mut players);
    objects.retain(|id| {
        let Some(reference) = state.source_identity(*id) else {
            return false;
        };
        Aim::Object(reference) != retarget.was[slot].1
            && can_finish(state, retarget, Aim::Object(reference))
    });
    players.retain(|p| {
        Aim::Player(*p) != retarget.was[slot].1 && can_finish(state, retarget, Aim::Player(*p))
    });
    if let Some(to) = retarget.change_to {
        objects.retain(|id| {
            state
                .object(*id)
                .is_some_and(|o| eval::matches(to, state, o, res.controller, res.source))
        });
        // A filter reads objects; only "any" lets a player through.
        if !matches!(to, Filter::Any) {
            players.clear();
        }
    }
    if retarget.players_only {
        objects.clear();
    }
    Some((objects, players))
}

/// Writes the finished change onto the spell, each target where the spell
/// kept it: an object in `targets`, in its place, and a player in
/// `target_players` or `chosen_player`, whichever held it.
fn write(state: &mut GameState, retarget: &Retarget) {
    state.capture_source_references();
    let references = retarget_references(retarget);
    let previous: Vec<_> = if retarget.copy {
        Vec::new()
    } else {
        retarget
            .was
            .iter()
            .filter_map(|(_, target)| match target {
                Aim::Object(reference) => Some(*reference),
                Aim::Player(_) => None,
            })
            .collect()
    };
    let previous_players = state
        .object(retarget.spell)
        .filter(|_| !retarget.copy)
        .map_or_else(Vec::new, targeted_players);
    let second_req = state
        .object(retarget.spell)
        .and_then(|obj| dependent::requirement(state, obj, retarget, 1, None));
    let Some(obj) = state.object_mut(retarget.spell) else {
        return;
    };
    let first_req = obj.target_req();
    obj.targets.clear();
    obj.target_players = SeatSet::new();
    // Activations also mirror a lone any-target player in `chosen_player`.
    // Replace both representations, or the old recipient survives beside the
    // new one when targeting and damage readers combine the two fields.
    let targets_players = first_req.is_some_and(|req| {
        matches!(
            req.spec,
            TargetSpec::AnyTarget
                | TargetSpec::AnyPlayer
                | TargetSpec::AnyOpponent
                | TargetSpec::OpponentOrObject(_)
                | TargetSpec::PlayerOrObject(_)
        )
    });
    if targets_players {
        obj.chosen_player = None;
    }
    let mut second = smallvec::SmallVec::new();
    let mut second_players = SeatSet::new();
    let mut extra: Vec<crate::object::ExtraTargetInstance> = obj
        .extra_target_instances()
        .iter()
        .map(|inst| crate::object::ExtraTargetInstance {
            targets: smallvec::SmallVec::new(),
            players: SeatSet::new(),
            req: inst.req,
        })
        .collect();
    // "Target player" keeps its one player in `chosen_player`; several are a
    // set, as they were announced.
    let one_player = first_req.is_some_and(|req| eval::names_only_players(&req.spec))
        && retarget.was.iter().filter(|(group, _)| *group == 0).count() == 1;
    for ((group, was), now) in retarget.was.iter().zip(&retarget.now) {
        let aim = now.unwrap_or(*was);
        match (*group, aim) {
            (0, Aim::Object(reference)) => obj.targets.push(reference.object),
            (0, Aim::Player(player)) => {
                if one_player {
                    obj.chosen_player = Some(player);
                } else {
                    obj.target_players.insert(player);
                }
            }
            (1, Aim::Object(reference)) => second.push(reference.object),
            (1, Aim::Player(player)) => {
                second_players.insert(player);
            }
            (g, Aim::Object(reference)) => {
                if let Some(inst) = extra.get_mut(usize::from(g - 2)) {
                    inst.targets.push(reference.object);
                }
            }
            (g, Aim::Player(player)) => {
                if let Some(inst) = extra.get_mut(usize::from(g - 2)) {
                    inst.players.insert(player);
                }
            }
        }
    }
    if targets_players && obj.target_players.len() == 1 {
        obj.chosen_player = obj.target_players.iter().next();
    }
    obj.set_second(second, second_req);
    obj.set_second_players(second_players);
    if !extra.is_empty() {
        obj.set_extra_targets(extra);
    }
    bind_retarget_references(state, retarget, references);
    state.capture_source_references();
    record_new_targets(state, retarget.spell, &previous, &previous_players);
}

fn bind_retarget_references(
    state: &mut GameState,
    retarget: &Retarget,
    references: Vec<(u8, u32, baylee_core::ids::DamageSourceRef)>,
) {
    let mut targets = crate::sources::TargetReferences::default();
    for (group, _, reference) in references {
        match group {
            0 => targets.first.push(reference),
            1 => targets.second.push(reference),
            g => {
                let idx = usize::from(g - 2);
                if targets.extra.len() <= idx {
                    targets.extra.resize_with(idx + 1, Vec::new);
                }
                targets.extra[idx].push(reference);
            }
        }
    }
    state.bind_target_references(retarget.spell, &targets);

    let second_targets_share = crate::engine::division::second_targets_share(state, retarget.spell);
    if let Some((_, shares)) = state
        .divided
        .iter_mut()
        .find(|(id, _)| *id == retarget.spell)
    {
        let shared = u8::from(second_targets_share);
        for (target, _) in shares {
            if let Some((slot, _)) = retarget
                .was
                .iter()
                .enumerate()
                .find(|(_, (group, aim))| *group == shared && *aim == *target)
                && let Some(new) = retarget.now[slot]
            {
                *target = new;
            }
        }
    }
}

/// Object slots compact when a target becomes a player. Carry the retained
/// incarnation with its target rather than re-reading its newer zone object.
fn retarget_references(retarget: &Retarget) -> Vec<(u8, u32, baylee_core::ids::DamageSourceRef)> {
    let mut new_indices = Vec::new();
    let mut references = Vec::new();
    for ((group, was), now) in retarget.was.iter().zip(&retarget.now) {
        let g = usize::from(*group);
        if new_indices.len() <= g {
            new_indices.resize(g + 1, 0_u32);
        }
        if let Aim::Object(reference) = now.unwrap_or(*was) {
            references.push((*group, new_indices[g], reference));
            new_indices[g] += 1;
        }
    }
    references
}

/// The players a spell or ability on the stack targets: those "any target"
/// put beside its objects, and the one a "target player" or "target
/// opponent" requirement chose.
fn targeted_players(obj: &crate::object::GameObject) -> Vec<PlayerId> {
    let mut players: Vec<_> = obj
        .target_players
        .iter()
        .chain(obj.chosen_player)
        .chain(obj.second_target_players().iter())
        .chain(
            obj.extra_target_instances()
                .iter()
                .flat_map(|inst| inst.players.iter()),
        )
        .collect();
    players.sort_unstable();
    players.dedup();
    players
}

fn requirement(obj: &crate::object::GameObject, group: u8) -> Option<TargetReq> {
    match group {
        0 => obj.target_req(),
        1 => obj.second_target_req(),
        g => obj
            .extra_target_instances()
            .get(usize::from(g - 2))
            .and_then(|inst| inst.req),
    }
}

/// Whether this staged choice leaves a distinct legal completion. The legal
/// alternatives are shared within one target group; each remaining slot can
/// also retain its original target even if that target is now illegal.
fn can_finish(state: &GameState, retarget: &Retarget, candidate: Aim) -> bool {
    let slot = retarget.now.len();
    let group = retarget.was[slot].0;
    let Some(obj) = state.object(retarget.spell) else {
        return false;
    };
    let Some(req) = dependent::requirement(state, obj, retarget, group, Some(candidate)) else {
        return false;
    };
    if !dependent::can_finish(state, obj, retarget, candidate)
        || !paired::can_finish(state, obj, retarget, candidate)
        || !related::can_finish(state, obj, retarget, candidate)
        || !distinct_groups_can_finish(state, obj, retarget, candidate)
    {
        return false;
    }
    let used: Vec<_> = retarget.was[..slot]
        .iter()
        .zip(&retarget.now)
        .filter(|((g, _), _)| *g == group)
        .map(|((_, old), new)| new.unwrap_or(*old))
        .collect();
    let value = |aim: Aim| match aim {
        Aim::Object(reference) => state
            .object(reference.object)
            .map(|object| object.characteristics().mana_value()),
        Aim::Player(_) => None,
    };
    let group_of = |aim: Aim| match aim {
        Aim::Object(reference) => eval::same_controller_group(state, reference.object),
        Aim::Player(_) => None,
    };
    let one_per_player = req.constraint() == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer)
        || state
            .recorded_one_per_player_group(retarget.spell, group, 0)
            .is_some();
    if one_per_player {
        let group_slot = u32::try_from(
            retarget.was[..slot]
                .iter()
                .filter(|(g, _)| *g == group)
                .count(),
        )
        .expect("target slot");
        let expected = state
            .recorded_one_per_player_group(retarget.spell, group, group_slot)
            .or_else(|| group_of(retarget.was[slot].1));
        if candidate != retarget.was[slot].1
            && (expected.is_none() || group_of(candidate) != expected)
        {
            return false;
        }
        return !used.contains(&candidate);
    }
    let conflicts = |left: Aim, right: Aim| conflict(state, &req, left, right);
    if used.iter().any(|&aim| conflicts(aim, candidate)) {
        return false;
    }
    let (objects, players) = eval::stack_retarget_options(state, obj, &req.spec);
    let mut available: Vec<Aim> = objects
        .into_iter()
        .filter_map(|id| state.source_identity(id).map(Aim::Object))
        .chain(players.into_iter().map(Aim::Player))
        .filter(|aim| {
            !conflicts(*aim, candidate) && !used.iter().any(|&used| conflicts(*aim, used))
        })
        .collect();
    let remaining: Vec<_> = retarget.was[slot + 1..]
        .iter()
        .filter(|(g, _)| *g == group)
        .collect();
    let change_all = retarget.change_to.is_some() && retarget.one.is_none();
    if change_all && remaining.len() == 1 {
        // Even when there is room for the last target, it must be able
        // to move. With two or more slots the original targets are
        // distinct and can trade places.
        available.retain(|aim| *aim != remaining[0].1);
    }
    for (_, original) in &remaining {
        if !change_all
            && !conflicts(*original, candidate)
            && !used.iter().any(|&aim| conflicts(aim, *original))
            && !available.contains(original)
            && dependent::may_keep(state, obj, retarget, group, *original)
        {
            available.push(*original);
        }
    }
    if req.distinct_mana_values {
        let mut values = std::collections::BTreeSet::new();
        available.retain(|aim| value(*aim).is_none_or(|value| values.insert(value)));
    }
    available.len() >= remaining.len()
        && leaves_room(
            state,
            obj,
            req,
            &used,
            candidate,
            &available,
            remaining.len(),
        )
}

/// Whether `candidate` leaves room under a limited total for the `open`
/// slots still to come, each at its lightest (CR 115.7d: the new targets are
/// legal as a group).
fn leaves_room(
    state: &GameState,
    obj: &crate::object::GameObject,
    req: TargetReq,
    used: &[Aim],
    candidate: Aim,
    available: &[Aim],
    open: usize,
) -> bool {
    let Some((of, most)) = req.total_at_most() else {
        return true;
    };
    let weigh = |aim: &Aim| match aim {
        Aim::Object(reference) => eval::target_total::weight(state, of, reference.object),
        Aim::Player(_) => 0,
    };
    let mut lightest: Vec<i64> = available.iter().map(weigh).collect();
    lightest.sort_unstable();
    let least = used.iter().map(weigh).sum::<i64>()
        + weigh(&candidate)
        + lightest[..open].iter().sum::<i64>();
    least <= eval::target_total::limit(most, obj.x_value, eval::target_total::event_amount(obj))
}

fn distinct_groups_can_finish(
    state: &GameState,
    obj: &crate::object::GameObject,
    retarget: &Retarget,
    candidate: Aim,
) -> bool {
    let any_distinct = retarget.was.iter().any(|&(g, _)| {
        requirement(obj, g).is_some_and(|r| {
            r.constraint()
                == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups)
        })
    });
    if !any_distinct {
        return true;
    }
    let slot = retarget.now.len();
    let cur_group = retarget.was[slot].0;
    let mut chosen: smallvec::SmallVec<[(u8, Aim); 4]> = retarget.was[..slot]
        .iter()
        .zip(&retarget.now)
        .map(|(&(g, old), &new)| (g, new.unwrap_or(old)))
        .collect();
    let cur_distinct = requirement(obj, cur_group).is_some_and(|r| {
        r.constraint() == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups)
    });
    if chosen.iter().any(|&(cg, prev)| {
        prev == candidate && (cg == cur_group || (cur_distinct && cg < cur_group))
    }) {
        return false;
    }
    chosen.push((cur_group, candidate));
    can_complete_retarget_distinct(state, obj, retarget, slot + 1, &mut chosen)
}

fn can_complete_retarget_distinct(
    state: &GameState,
    obj: &crate::object::GameObject,
    retarget: &Retarget,
    idx: usize,
    chosen: &mut smallvec::SmallVec<[(u8, Aim); 4]>,
) -> bool {
    if idx >= retarget.was.len() {
        return true;
    }
    let (g, old_aim) = retarget.was[idx];
    let first_choice = chosen.iter().find(|&&(cg, _)| cg == 0).map(|&(_, a)| a);
    let Some(r) = dependent::requirement(state, obj, retarget, g, first_choice) else {
        return false;
    };
    let distinct_prior =
        r.constraint() == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups);
    let collides = |aim: Aim, chosen: &[(u8, Aim)]| {
        chosen
            .iter()
            .any(|&(cg, prev)| prev == aim && (cg == g || (distinct_prior && cg < g)))
    };
    if retarget.change_to.is_none()
        && !collides(old_aim, chosen)
        && dependent::may_keep(state, obj, retarget, g, old_aim)
    {
        chosen.push((g, old_aim));
        let ok = can_complete_retarget_distinct(state, obj, retarget, idx + 1, chosen);
        chosen.pop();
        if ok {
            return true;
        }
    }
    let (objs, pls) = eval::stack_retarget_options(state, obj, &r.spec);
    let rem = retarget.was.len() - idx;
    let obj_cap = if !r.distinct_mana_values
        && r.constraint() != Some(baylee_cards_dsl::TargetConstraint::SameController)
    {
        rem
    } else {
        usize::MAX
    };
    let mut tested_objs = 0_usize;
    for id in objs {
        let Some(reference) = state.source_identity(id) else {
            continue;
        };
        let aim = Aim::Object(reference);
        if aim == old_aim || collides(aim, chosen) {
            continue;
        }
        tested_objs += 1;
        chosen.push((g, aim));
        let ok = can_complete_retarget_distinct(state, obj, retarget, idx + 1, chosen);
        chosen.pop();
        if ok {
            return true;
        }
        if tested_objs >= obj_cap {
            break;
        }
    }
    for p in pls {
        let aim = Aim::Player(p);
        if aim == old_aim || collides(aim, chosen) {
            continue;
        }
        chosen.push((g, aim));
        let ok = can_complete_retarget_distinct(state, obj, retarget, idx + 1, chosen);
        chosen.pop();
        if ok {
            return true;
        }
    }
    false
}

/// Journal each newly acquired target once, objects and players. Copies pass
/// empty previous sets after choosing their final targets (CR 707.10c);
/// retargeting passes both original target groups, so a retained target cannot
/// trigger a second ward.
pub(super) fn record_new_targets(
    state: &mut GameState,
    spell: ObjectId,
    previous: &[baylee_core::ids::DamageSourceRef],
    previous_players: &[PlayerId],
) {
    let Some(obj) = state.object(spell) else {
        return;
    };
    let controller = obj.controller;
    let players: Vec<_> = targeted_players(obj)
        .into_iter()
        .filter(|p| !previous_players.contains(p))
        .collect();
    let mut targets = Vec::new();
    for second in [false, true] {
        let ids = if second {
            obj.second_targets()
        } else {
            &obj.targets
        };
        for index in 0..ids.len() {
            if let Some(reference) = state.recorded_target_reference(
                spell,
                second,
                u32::try_from(index).expect("target slot"),
            ) && !previous.contains(&reference)
                && state.source_identity(reference.object) == Some(reference)
            {
                targets.push(reference);
            }
        }
    }
    for (group, inst) in obj.extra_target_instances().iter().enumerate() {
        let group = u32::try_from(group).expect("extra target group");
        for index in 0..inst.targets.len() {
            if let Some(reference) = state.recorded_extra_target_reference(
                spell,
                group,
                u32::try_from(index).expect("target slot"),
            ) && !previous.contains(&reference)
                && state.source_identity(reference.object) == Some(reference)
            {
                targets.push(reference);
            }
        }
    }
    targets.sort_unstable();
    targets.dedup();
    for target in targets {
        state.journal.record(crate::event::GameEvent::BecameTarget {
            object: spell,
            target: target.object,
            controller,
        });
    }
    for player in players {
        state
            .journal
            .record(crate::event::GameEvent::PlayerBecameTarget {
                object: spell,
                player,
                controller,
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::synthetic::{SyntheticLookup, preset};
    use crate::event::GameEvent;
    use crate::object::ObjectKind;
    use crate::zone::ZoneLocation;

    #[test]
    fn replacing_an_object_with_a_player_keeps_later_historical_target_incarnations() {
        let mut state =
            GameState::from_preset(&preset(412, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let caster = PlayerId::new(0);
        let name = state.names.intern("retarget source");
        let spell = state.create_bare(caster, ObjectKind::Spell, name, ZoneLocation::Stack);
        let first = state.create_bare(
            caster,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let kept = state.create_bare(
            caster,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let kept_ref = state.source_identity(kept).unwrap();
        let first_ref = state.source_identity(first).unwrap();
        state
            .object_mut(spell)
            .unwrap()
            .targets
            .extend([first, kept]);
        state
            .move_object(
                kept,
                ZoneLocation::Hand(caster),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                kept,
                ZoneLocation::Battlefield,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        write(
            &mut state,
            &Retarget {
                spell,
                change_to: None,
                was: vec![(0, Aim::Object(first_ref)), (0, Aim::Object(kept_ref))],
                now: vec![Some(Aim::Player(caster)), None],
                copy: false,
                players_only: false,
                one: None,
            },
        );
        assert_eq!(state.object(spell).unwrap().targets.as_slice(), &[kept]);
        assert_eq!(state.recorded_stack_target(spell, 0), Some(kept_ref));
        assert_eq!(state.recorded_stack_target(spell, 1), None);
        assert_ne!(state.source_identity(kept), Some(kept_ref));
    }

    #[test]
    fn target_acquisition_ignores_retained_targets_and_deduplicates_both_slots() {
        let mut state =
            GameState::from_preset(&preset(408, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let player = PlayerId::new(1);
        let name = state.names.intern("copy");
        let spell = state.create_bare(player, ObjectKind::Spell, name, ZoneLocation::Stack);
        let first = state.create_bare(
            player,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let second = state.create_bare(
            player,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let first_ref = state.source_identity(first).unwrap();
        let second_ref = state.source_identity(second).unwrap();
        let obj = state.object_mut(spell).unwrap();
        obj.targets.extend([first, second]);
        obj.set_second(smallvec::smallvec![second], None);
        state.capture_source_references();
        let start = state.journal.len();
        record_new_targets(&mut state, spell, &[second_ref, first_ref], &[]);
        assert_eq!(
            state.journal.len(),
            start,
            "keeping or reordering targets is not acquiring them"
        );
        record_new_targets(&mut state, spell, &[first_ref], &[]);
        assert_eq!(
            state.journal.entries()[start..]
                .iter()
                .map(|e| &e.event)
                .collect::<Vec<_>>(),
            vec![&GameEvent::BecameTarget {
                object: spell,
                target: second,
                controller: player
            }]
        );
        let start = state.journal.len();
        record_new_targets(&mut state, spell, &[], &[]);
        let targets: Vec<_> = state.journal.entries()[start..]
            .iter()
            .map(|e| match e.event {
                GameEvent::BecameTarget { target, .. } => target,
                _ => panic!("only targeting events"),
            })
            .collect();
        assert_eq!(
            targets,
            [first, second],
            "a copy acquires both targets, each just once"
        );
    }
    /// A player a copy or a retarget newly aims at is journalled too, once,
    /// whichever of the two fields holds it — and a player the spell already
    /// held is not (Leovold reads this for "you … become the target").
    #[test]
    fn a_newly_targeted_player_is_journalled_and_a_kept_one_is_not() {
        let mut state =
            GameState::from_preset(&preset(409, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let caster = PlayerId::new(1);
        let (kept, new) = (PlayerId::new(0), PlayerId::new(1));
        let name = state.names.intern("copy");
        let spell = state.create_bare(caster, ObjectKind::Spell, name, ZoneLocation::Stack);
        let obj = state.object_mut(spell).unwrap();
        obj.target_players.insert(kept);
        obj.chosen_player = Some(new);
        let start = state.journal.len();
        record_new_targets(&mut state, spell, &[], &[kept]);
        assert_eq!(
            state.journal.entries()[start..]
                .iter()
                .map(|e| &e.event)
                .collect::<Vec<_>>(),
            vec![&GameEvent::PlayerBecameTarget {
                object: spell,
                player: new,
                controller: caster
            }]
        );
    }
    #[test]
    fn copied_divisions_follow_object_player_swaps_without_changing_amounts() {
        let mut state =
            GameState::from_preset(&preset(410, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let player = PlayerId::new(0);
        let opponent = PlayerId::new(1);
        let name = state.names.intern("divided spell");
        let spell = state.create_bare(player, ObjectKind::Spell, name, ZoneLocation::Stack);
        let target = state.create_bare(
            opponent,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        state.object_mut(target).unwrap().base_mut().types = baylee_core::types::TypeSet::CREATURE;
        let reference = state.source_identity(target).unwrap();
        let object = state.object_mut(spell).unwrap();
        object.set_target_req(Some(TargetReq::up_to(TargetSpec::AnyTarget, 4)));
        object.targets.push(target);
        object.target_players.insert(opponent);
        let original_shares = vec![(Aim::Object(reference), 3), (Aim::Player(opponent), 1)];
        state.divided.push((spell, original_shares.clone()));
        let original = state.source_identity(spell).unwrap();
        let copy = crate::resolve::copy_spell(
            &mut state,
            original,
            player,
            &[],
            crate::text_changes::TextChangeMap::IDENTITY,
        )
        .unwrap();
        assert_eq!(
            state.divided.iter().find(|(id, _)| *id == copy).unwrap().1,
            original_shares
        );
        let choice = Retarget {
            spell: copy,
            change_to: None,
            was: vec![(0, Aim::Object(reference)), (0, Aim::Player(opponent))],
            now: vec![Some(Aim::Player(opponent)), Some(Aim::Object(reference))],
            copy: true,
            players_only: false,
            one: None,
        };
        write(&mut state, &choice);
        assert_eq!(
            state.divided.iter().find(|(id, _)| *id == copy).unwrap().1,
            vec![(Aim::Player(opponent), 3), (Aim::Object(reference), 1)]
        );
        assert_eq!(
            state.divided.iter().find(|(id, _)| *id == spell).unwrap().1,
            original_shares
        );
        assert_eq!(state.recorded_stack_target(copy, 0), Some(reference));
        let copy_ref = state.source_identity(copy).unwrap();
        let copied_again = crate::resolve::copy_spell(
            &mut state,
            copy_ref,
            player,
            &[],
            crate::text_changes::TextChangeMap::IDENTITY,
        )
        .unwrap();
        assert_eq!(
            state
                .divided
                .iter()
                .find(|(id, _)| *id == copied_again)
                .unwrap()
                .1,
            vec![(Aim::Player(opponent), 3), (Aim::Object(reference), 1)]
        );
    }

    #[test]
    fn staged_swaps_preserve_targets_and_require_a_legal_completion() {
        let mut state =
            GameState::from_preset(&preset(410, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let player = PlayerId::new(0);
        let name = state.names.intern("retarget test");
        let spell = state.create_bare(player, ObjectKind::Spell, name, ZoneLocation::Stack);
        let a = state.create_bare(
            player,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let b = state.create_bare(
            player,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        for id in [a, b] {
            state.object_mut(id).unwrap().base_mut().types = baylee_core::types::TypeSet::CREATURE;
        }
        let obj = state.object_mut(spell).unwrap();
        obj.set_target_req(Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))));
        obj.targets.extend([a, b]);
        let a_ref = state.source_identity(a).unwrap();
        let b_ref = state.source_identity(b).unwrap();
        let mut choice = Retarget {
            spell,
            change_to: None,
            was: vec![(0, Aim::Object(a_ref)), (0, Aim::Object(b_ref))],
            now: vec![],
            copy: true,
            players_only: false,
            one: None,
        };
        assert!(
            can_finish(&state, &choice, Aim::Object(b_ref)),
            "the complete swap is legal"
        );
        choice.now.push(Some(Aim::Object(b_ref)));
        assert!(
            !can_finish(&state, &choice, Aim::Object(b_ref)),
            "the second target cannot retain a duplicate"
        );
        assert!(can_finish(&state, &choice, Aim::Object(a_ref)));
        choice.now.push(Some(Aim::Object(a_ref)));
        state.divided.push((
            spell,
            vec![(Aim::Object(a_ref), 3), (Aim::Object(b_ref), 1)],
        ));
        write(&mut state, &choice);
        assert_eq!(
            state.object(spell).unwrap().targets.as_slice(),
            &[b, a],
            "staged writes cannot overwrite both occurrences"
        );
        assert_eq!(
            state.divided[0].1,
            vec![(Aim::Object(b_ref), 3), (Aim::Object(a_ref), 1)],
            "each fixed damage share moves with its slot"
        );
        choice.now.clear();
        state.object_mut(a).unwrap().base_mut().types = baylee_core::types::TypeSet::ARTIFACT;
        assert!(
            !can_finish(&state, &choice, Aim::Object(b_ref)),
            "a swap may not make a newly chosen target illegal"
        );
        assert!(
            can_finish(&state, &choice, Aim::Object(a_ref)),
            "the existing illegal target can remain unchanged"
        );
    }
    /// One first target and several second ones: what they share moves with
    /// the second group, even where one creature is a target of both.
    #[test]
    fn shares_of_the_second_targets_follow_the_second_targets() {
        static ABILITIES: &[baylee_cards_dsl::AbilityDef] =
            &[baylee_cards_dsl::prelude::triggered!(
                baylee_cards_dsl::Trigger::ETB,
                &[baylee_cards_dsl::Effect::WithSecondTarget(&[
                    baylee_cards_dsl::Effect::PutCountersDivided {
                        kind: baylee_cards_dsl::CounterKind::P1P1,
                        amount: baylee_cards_dsl::Amount::Fixed(3),
                    }
                ])],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
                second_targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3))
            )];
        let mut state =
            GameState::from_preset(&preset(502, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let player = PlayerId::new(0);
        let name = state.names.intern("second group probe");
        let ability = state.create_bare(player, ObjectKind::Spell, name, ZoneLocation::Stack);
        let [a, b, c] = [(); 3].map(|()| {
            let id = state.create_bare(
                player,
                ObjectKind::Permanent,
                name,
                ZoneLocation::Battlefield,
            );
            state.object_mut(id).unwrap().base_mut().types = baylee_core::types::TypeSet::CREATURE;
            id
        });
        let [a_ref, b_ref, c_ref] = [a, b, c].map(|id| state.source_identity(id).unwrap());
        let creature = TargetSpec::Object(&Filter::CREATURE);
        let obj = state.object_mut(ability).unwrap();
        obj.set_target_req(Some(TargetReq::one(creature)));
        obj.targets.push(a);
        obj.set_second(
            [a].into_iter().collect(),
            Some(TargetReq::up_to(creature, 3)),
        );
        obj.ability = Some(crate::object::AbilityLoc {
            card: None,
            index: 0,
            source: a,
        });
        obj.take_abilities(crate::object::AbilityList {
            abilities: ABILITIES.into(),
            ..crate::object::AbilityList::NONE
        });
        state.divided.push((ability, vec![(Aim::Object(a_ref), 3)]));
        write(
            &mut state,
            &Retarget {
                spell: ability,
                change_to: None,
                was: vec![(0, Aim::Object(a_ref)), (1, Aim::Object(a_ref))],
                now: vec![Some(Aim::Object(b_ref)), Some(Aim::Object(c_ref))],
                copy: true,
                players_only: false,
                one: None,
            },
        );
        assert_eq!(state.divided[0].1, vec![(Aim::Object(c_ref), 3)]);
    }
    #[test]
    fn target_events_distinguish_kept_old_incarnation_from_the_returned_creature() {
        let mut state =
            GameState::from_preset(&preset(503, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let player = PlayerId::new(0);
        let name = state.names.intern("target event probe");
        let target = state.create_bare(
            player,
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let original = state.source_identity(target).unwrap();
        let spell = state.create_bare(player, ObjectKind::Spell, name, ZoneLocation::Stack);
        state.object_mut(spell).unwrap().targets.push(target);
        state
            .move_object(
                target,
                ZoneLocation::Hand(player),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                target,
                ZoneLocation::Battlefield,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        let current = state.source_identity(target).unwrap();
        let start = state.journal.len();
        write(
            &mut state,
            &Retarget {
                spell,
                change_to: None,
                was: vec![(0, Aim::Object(original))],
                now: vec![None],
                copy: true,
                players_only: false,
                one: None,
            },
        );
        assert_eq!(
            state.journal.len(),
            start,
            "copying an illegal old target cannot trigger the returned creature's ward"
        );
        write(
            &mut state,
            &Retarget {
                spell,
                change_to: None,
                was: vec![(0, Aim::Object(original))],
                now: vec![Some(Aim::Object(current))],
                copy: false,
                players_only: false,
                one: None,
            },
        );
        assert_eq!(state.journal.entries()[start..].iter().filter(|entry| matches!(entry.event, GameEvent::BecameTarget { target: id, .. } if id == target)).count(), 1);
        assert_eq!(
            state.recorded_target_reference(spell, false, 0),
            Some(current)
        );
        write(
            &mut state,
            &Retarget {
                spell,
                change_to: None,
                was: vec![(0, Aim::Object(current))],
                now: vec![Some(Aim::Player(player))],
                copy: false,
                players_only: false,
                one: None,
            },
        );
        assert_eq!(state.recorded_target_reference(spell, false, 0), None);
        assert!(
            !state.source_referenced_by(current).contains(&spell),
            "compaction drops obsolete object references"
        );
    }
}
