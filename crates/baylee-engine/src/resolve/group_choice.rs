//! `Effect::ChooseThenAllAtOnce`: every player has things chosen in turn
//! order, knowing what was chosen before (CR 101.4), and then one thing
//! happens to all of them at once.
//!
//! Package d2-3.

use baylee_cards_dsl::{FallsOn, Fate, GroupChoice};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

use super::asking::{Answer, Asking};
use super::{AwaitingOp, HeldChoice, Resolution, amount2, matches_in_resolution, players_of};
use crate::choice::{ChoicePrompt, Pending};
use crate::event::{Cause, ChosenAction, GameEvent};
use crate::state::GameState;
use crate::zone::{Zone, ZoneLocation, ZonePosition};

/// How far the choosing has come. Nothing has moved yet.
#[derive(Clone, Debug, Hash)]
pub struct Choosing {
    what: &'static GroupChoice,
    /// In the order they are asked.
    players: Vec<PlayerId>,
    current: usize,
    pick: usize,
    chosen: Vec<Chosen>,
}

/// One chosen permanent or card.
#[derive(Clone, Copy, Debug, Hash)]
struct Chosen {
    player: PlayerId,
    object: DamageSourceRef,
    /// A card in a hand: the others know that it was chosen and not which.
    in_hand: bool,
}

impl Choosing {
    /// What the players before the one being asked have settled.
    pub(super) fn held_choices(&self, state: &GameState) -> Vec<HeldChoice> {
        let done = &self.players[..self.current.min(self.players.len())];
        let action = match self.what.fate {
            Fate::Sacrifice => ChosenAction::Sacrifice,
            // The view has no word for an exile; that it is chosen to go is
            // what the later players are owed.
            Fate::Destroy | Fate::Exile => ChosenAction::Destroy,
            Fate::PhaseOut => return Vec::new(),
        };
        match self.what.falls_on {
            FallsOn::Chosen => self
                .chosen
                .iter()
                .filter(|chosen| done.contains(&chosen.player))
                .filter(|chosen| still_there(state, chosen))
                .map(|chosen| HeldChoice {
                    player: chosen.player,
                    object: (!chosen.in_hand).then_some(chosen.object.object),
                    action: if chosen.in_hand {
                        ChosenAction::Discard
                    } else {
                        action
                    },
                })
                .collect(),
            // What they keep is told by `GameEvent::CardsKept`.
            FallsOn::TheRest(_) => Vec::new(),
        }
    }
}

fn still_there(state: &GameState, chosen: &Chosen) -> bool {
    state.object(chosen.object.object).is_some_and(|object| {
        object.version == chosen.object.version
            && if chosen.in_hand {
                object.zone == Zone::Hand
            } else {
                object.zone == Zone::Battlefield
                    && object.controller == chosen.player
                    && !object.status.contains(crate::object::Status::PHASED_OUT)
            }
    })
}

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    what: &'static GroupChoice,
) -> Option<Pending> {
    let mut players = players_of(what.players, state, res.controller, res);
    players.retain(|&player| !state.has_left(player));
    let seats = state.players.len();
    let first = if what.from_you {
        state.apnap_distance(res.controller)
    } else {
        0
    };
    players.sort_by_key(|&player| (state.apnap_distance(player) + seats - first) % seats);
    ask(
        state,
        res,
        Choosing {
            what,
            players,
            current: 0,
            pick: 0,
            chosen: Vec::new(),
        },
    )
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut choosing: Choosing,
    answer: Answer<'_>,
) -> Option<Pending> {
    if let Answer::Objects(objects) = answer
        && let Some(&player) = choosing.players.get(choosing.current)
    {
        let options = options(state, res, &choosing, player, choosing.pick);
        for &object in objects {
            if options.contains(&object) {
                take(state, &mut choosing, player, object);
            }
        }
    }
    choosing.pick += 1;
    ask(state, res, choosing)
}

fn take(state: &GameState, choosing: &mut Choosing, player: PlayerId, object: ObjectId) {
    let Some(found) = state.object(object) else {
        return;
    };
    let already = choosing.chosen.iter().any(|c| c.object.object == object);
    if !already {
        choosing.chosen.push(Chosen {
            player,
            object: DamageSourceRef {
                object,
                version: found.version,
            },
            in_hand: found.zone == Zone::Hand,
        });
    }
}

/// Everything of `player`'s that fits the pick, chosen already or not.
fn fitting(
    state: &GameState,
    res: &Resolution,
    what: &GroupChoice,
    player: PlayerId,
    pick: usize,
) -> Vec<ObjectId> {
    let Some(pick) = what.picks.get(pick) else {
        return Vec::new();
    };
    let mut found: Vec<ObjectId> = state
        .battlefield_seen()
        .filter(|&id| {
            state.object(id).is_some_and(|object| {
                object.controller == player
                    && (what.fate != Fate::Sacrifice
                        || state.can_be_sacrificed(id, Some(res.controller)))
                    && matches_in_resolution(
                        pick.filter,
                        state,
                        object,
                        res.controller,
                        res,
                        Some(player),
                    )
            })
        })
        .collect();
    if pick.or_hand {
        found.extend(state.zones.list(ZoneLocation::Hand(player)).iter().copied());
    }
    found
}

/// What `player` may answer the pick with.
fn options(
    state: &GameState,
    res: &Resolution,
    choosing: &Choosing,
    player: PlayerId,
    pick: usize,
) -> Vec<ObjectId> {
    let what = choosing.what;
    let mut here = fitting(state, res, what, player, pick);
    if matches!(what.falls_on, FallsOn::TheRest(_)) {
        return here;
    }
    // One thing is chosen for one pick only, and nobody may choose so that a
    // later pick finds less than it could have: the artifact creature goes
    // as the artifact when there is another creature and no other artifact.
    let free = |id: &ObjectId| !choosing.chosen.iter().any(|c| c.object.object == *id);
    here.retain(free);
    let later: Vec<Vec<ObjectId>> = (pick + 1..what.picks.len())
        .map(|pick| {
            let mut found = fitting(state, res, what, player, pick);
            found.retain(free);
            found
        })
        .collect();
    if later.is_empty() {
        return here;
    }
    let left = |without: ObjectId| {
        let kinds: Vec<Vec<ObjectId>> = later
            .iter()
            .map(|found| found.iter().copied().filter(|&id| id != without).collect())
            .collect();
        most_paired(&kinds)
    };
    let best = here.iter().map(|&id| left(id)).max().unwrap_or(0);
    here.retain(|&id| left(id) == best);
    here
}

/// The most lists that can each be given a member of their own.
fn most_paired(lists: &[Vec<ObjectId>]) -> usize {
    fn give(
        lists: &[Vec<ObjectId>],
        list: usize,
        tried: &mut Vec<ObjectId>,
        given: &mut Vec<(ObjectId, usize)>,
    ) -> bool {
        for &id in &lists[list] {
            if tried.contains(&id) {
                continue;
            }
            tried.push(id);
            let holder = given.iter().position(|&(held, _)| held == id);
            match holder {
                None => {
                    given.push((id, list));
                    return true;
                }
                Some(at) => {
                    let other = given[at].1;
                    if give(lists, other, tried, given) {
                        // `other` holds something else now.
                        let at = given
                            .iter()
                            .position(|&(held, by)| held == id && by == other)
                            .expect("the pair is only replaced here");
                        given[at].1 = list;
                        return true;
                    }
                }
            }
        }
        false
    }
    let mut given = Vec::new();
    (0..lists.len())
        .filter(|&list| give(lists, list, &mut Vec::new(), &mut given))
        .count()
}

fn ask(state: &mut GameState, res: &mut Resolution, mut choosing: Choosing) -> Option<Pending> {
    let what = choosing.what;
    while let Some(&player) = choosing.players.get(choosing.current) {
        let pick = what.picks.get(choosing.pick);
        let Some(pick) = pick.filter(|_| !state.has_left(player)) else {
            let kept: Vec<ObjectId> = choosing
                .chosen
                .iter()
                .filter(|chosen| chosen.player == player)
                .map(|chosen| chosen.object.object)
                .collect();
            if matches!(what.falls_on, FallsOn::TheRest(_)) && !kept.is_empty() {
                state.journal.record(GameEvent::CardsKept {
                    player,
                    cards: kept,
                });
            }
            choosing.current += 1;
            choosing.pick = 0;
            continue;
        };
        let options = options(state, res, &choosing, player, choosing.pick);
        let count = usize::try_from(amount2(&pick.count, state, res.controller, res))
            .unwrap_or(usize::MAX)
            .min(options.len());
        if count == 0 {
            choosing.pick += 1;
            continue;
        }
        if count == options.len() && !pick.up_to {
            for object in options {
                take(state, &mut choosing, player, object);
            }
            choosing.pick += 1;
            continue;
        }
        let max = u8::try_from(count).unwrap_or(u8::MAX);
        let pending = Pending::ChooseCards {
            player: if what.you_choose {
                res.controller
            } else {
                player
            },
            options,
            min: if pick.up_to { 0 } else { max },
            max,
            prompt: match (what.falls_on, what.fate) {
                (FallsOn::TheRest(_), _) => ChoicePrompt::KeepPermanents,
                (FallsOn::Chosen, Fate::Sacrifice) => ChoicePrompt::SacrificeFor { player },
                (FallsOn::Chosen, _) => ChoicePrompt::Generic,
            },
            total: None,
        };
        res.awaiting = Some(AwaitingOp::Asking(Box::new(Asking::Group(choosing))));
        return Some(pending);
    }
    all_at_once(state, res, &choosing);
    None
}

fn all_at_once(state: &mut GameState, res: &mut Resolution, choosing: &Choosing) {
    let struck: Vec<ObjectId> = match choosing.what.falls_on {
        FallsOn::Chosen => choosing
            .chosen
            .iter()
            .filter(|chosen| !state.has_left(chosen.player) && still_there(state, chosen))
            .map(|chosen| chosen.object.object)
            .collect(),
        FallsOn::TheRest(filter) => state
            .battlefield_seen()
            .filter(|&id| {
                state.object(id).is_some_and(|object| {
                    choosing.players.contains(&object.controller)
                        && !choosing.chosen.iter().any(|chosen| {
                            chosen.object.object == id && chosen.object.version == object.version
                        })
                        && matches_in_resolution(
                            filter,
                            state,
                            object,
                            res.controller,
                            res,
                            Some(object.controller),
                        )
                })
            })
            .collect(),
    };
    match choosing.what.fate {
        Fate::Destroy => crate::sba::destroy_all(state, &struck, false),
        Fate::Sacrifice => {
            let _ = super::sacrifice_in_resolution(state, res, &struck, Some(res.controller));
        }
        Fate::PhaseOut => state.phase_out(&struck),
        Fate::Exile => {
            // Each leaves the battlefield beside the others: what looks back
            // on it sees the board before any of them went (CR 603.10a).
            let leaving: Vec<_> = struck
                .iter()
                .map(|&id| (id, state.departure_snapshot(id)))
                .collect();
            for (id, departure) in leaving {
                let Some(owner) = state.object(id).map(|object| object.owner) else {
                    continue;
                };
                let _ = state.move_object_with_departure(
                    id,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                    departure,
                );
            }
        }
    }
}
