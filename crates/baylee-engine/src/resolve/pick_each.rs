//! One card of each kind, all moved at once (`Effect::PickEach`): "look at
//! the top four cards of your library. You may reveal a creature card and/or
//! a land card from among them and put them into your hand. Put the rest on
//! the bottom of your library in any order."
//!
//! The picks are asked one after another, in the order the card names them,
//! because one card may fit two of them and is taken for one only. Nothing
//! moves before the last answer: the cards then change zones as one event,
//! so "whenever one or more" sees them together, and permanents among them
//! enter together.

use baylee_cards_dsl::{CardPick, ChooseMove, Effect, Filter, PickFrom};
use baylee_core::ids::{DamageSourceRef, ObjectId};

use super::{AwaitingOp, Resolution, wave13a};
use crate::choice::{ChoicePrompt, Pending};
use crate::event::GameEvent;
use crate::state::GameState;
use crate::zone::ZoneLocation;

/// The cards on offer and what was picked so far.
#[derive(Clone, Debug, Hash)]
pub struct Picking {
    /// Every card on offer, as the incarnation it was then.
    cards: Vec<DamageSourceRef>,
    /// The cards only the picking player sees, and all of those: the ones
    /// no pick fits as well. Empty when everybody sees the cards.
    looked: Vec<ObjectId>,
    /// The picked cards are shown before they move.
    reveal_picked: bool,
    picks: &'static [CardPick],
    rest: ChooseMove,
    /// The pick whose answer is awaited; past the last one all are answered.
    next: usize,
    /// Picked cards with the pick each was taken for.
    chosen: Vec<(usize, ObjectId)>,
    /// Whether the player has been asked anything, and so has seen the cards.
    asked: bool,
    op: Effect,
}

impl Picking {
    /// Cards only the picking player may see while they are asked.
    pub(crate) fn looked(&self) -> &[ObjectId] {
        &self.looked
    }

    // Lane zones2: the parts `Effect::PickDifferent` asks for in its own way.

    /// What the pick awaited fits, without the cards taken before.
    pub(super) fn options(&self, state: &GameState, res: &Resolution) -> Vec<ObjectId> {
        let you = res.controller;
        let Some(pick) = self.picks.get(self.next) else {
            return Vec::new();
        };
        self.cards
            .iter()
            .filter(|card| !self.taken().any(|picked| picked == card.object))
            .filter(|card| {
                state.object(card.object).is_some_and(|o| {
                    o.version == card.version
                        && super::matches_in_resolution(pick.filter, state, o, you, res, Some(you))
                })
            })
            .map(|card| card.object)
            .collect()
    }

    /// The cards picked so far.
    pub(super) fn taken(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.chosen.iter().map(|&(_, card)| card)
    }

    /// Takes a card for the pick awaited, if it is on offer.
    pub(super) fn take(&mut self, card: ObjectId) {
        if self.cards.iter().any(|c| c.object == card) && !self.taken().any(|picked| picked == card)
        {
            self.chosen.push((self.next, card));
        }
    }

    pub(super) fn prompt(&self) -> ChoicePrompt {
        let to = self.picks.get(self.next).map_or(self.rest, |pick| pick.to);
        wave13a::choose_prompt_for(baylee_cards_dsl::ChooseZone::Found, to)
    }
}

/// Every pick is answered: the cards move.
pub(super) fn done(
    state: &mut GameState,
    res: &mut Resolution,
    mut picking: Picking,
) -> Option<Pending> {
    picking.next = picking.picks.len();
    ask(state, res, picking)
}

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    from: PickFrom,
    picks: &'static [CardPick],
    rest: ChooseMove,
    op: Effect,
) -> Option<Pending> {
    let picking = on_offer(state, res, from, picks, rest, op);
    ask(state, res, picking)
}

/// The cards `from` names, shown to everybody where it says so.
pub(super) fn on_offer(
    state: &mut GameState,
    res: &mut Resolution,
    from: PickFrom,
    picks: &'static [CardPick],
    rest: ChooseMove,
    op: Effect,
) -> Picking {
    let you = res.controller;
    let (count, private, reveal_picked) = match from {
        PickFrom::RevealedTop(count) => (Some(count), false, false),
        PickFrom::LookedTop {
            count,
            reveal_picked,
        } => (Some(count), true, reveal_picked),
        PickFrom::Zone(_) => (None, false, false),
    };
    let ids: Vec<ObjectId> = match (from, count) {
        (PickFrom::Zone(zone), _) => {
            wave13a::collect_choose_zone_candidates(state, res, zone, &Filter::Any, you)
                .into_iter()
                .map(|(id, _, _)| id)
                .collect()
        }
        (_, count) => {
            let n = count.map_or(0, |count| super::amount2(&count, state, you, res));
            state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(n as usize)
                .copied()
                .collect()
        }
    };
    if matches!(from, PickFrom::RevealedTop(_)) && !ids.is_empty() {
        state.journal.record(GameEvent::Revealed {
            player: you,
            cards: ids.clone(),
        });
    }
    let looked = if private { ids.clone() } else { Vec::new() };
    let cards = ids
        .into_iter()
        .filter_map(|id| state.source_identity(id))
        .collect();
    Picking {
        cards,
        looked,
        reveal_picked,
        picks,
        rest,
        next: 0,
        chosen: Vec::new(),
        asked: false,
        op,
    }
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut picking: Picking,
    chosen: &[ObjectId],
) -> Option<Pending> {
    if picking.next < picking.picks.len() {
        if let Some(&card) = chosen.first()
            && picking.cards.iter().any(|c| c.object == card)
            && !picking.chosen.iter().any(|&(_, picked)| picked == card)
        {
            picking.chosen.push((picking.next, card));
        }
        picking.next += 1;
    }
    ask(state, res, picking)
}

fn ask(state: &mut GameState, res: &mut Resolution, mut picking: Picking) -> Option<Pending> {
    let you = res.controller;
    while picking.next < picking.picks.len() {
        let options = picking.options(state, res);
        if options.is_empty() {
            picking.next += 1;
            continue;
        }
        let prompt = picking.prompt();
        picking.asked = true;
        res.awaiting = Some(AwaitingOp::PickEach(Box::new(picking)));
        return Some(Pending::ChooseCards {
            player: you,
            options,
            min: 0,
            max: 1,
            prompt,
            total: None,
        });
    }
    // Looked at, and none of them fits: the player still sees them.
    if !picking.looked.is_empty() && !picking.asked {
        picking.asked = true;
        res.awaiting = Some(AwaitingOp::PickEach(Box::new(picking)));
        return Some(Pending::ChooseCards {
            player: you,
            options: Vec::new(),
            min: 0,
            max: 0,
            prompt: ChoicePrompt::LookAtLibrary,
            total: None,
        });
    }
    finish(state, res, picking)
}

/// Every answer is in: all the cards move in one event.
fn finish(state: &mut GameState, res: &mut Resolution, mut picking: Picking) -> Option<Pending> {
    let you = res.controller;
    let live: Vec<ObjectId> = picking
        .cards
        .iter()
        .filter(|card| {
            state
                .object(card.object)
                .is_some_and(|o| o.version == card.version)
        })
        .map(|card| card.object)
        .collect();
    let mut groups: Vec<(ChooseMove, Vec<ObjectId>)> = Vec::new();
    for &(pick, card) in &picking.chosen {
        if !live.contains(&card) {
            continue;
        }
        let to = picking.picks[pick].to;
        match groups.iter_mut().find(|(movement, _)| *movement == to) {
            Some((_, cards)) => cards.push(card),
            None => groups.push((to, vec![card])),
        }
    }
    let picked: Vec<ObjectId> = groups.iter().flat_map(|(_, c)| c.iter().copied()).collect();
    let rest: Vec<ObjectId> = live
        .into_iter()
        .filter(|card| !picked.contains(card))
        .collect();
    if picking.reveal_picked && !picked.is_empty() {
        state.journal.record(GameEvent::Revealed {
            player: you,
            cards: picked.clone(),
        });
        // A commander's owner may still be asked, and the question returns here.
        picking.reveal_picked = false;
    }
    let mut planned = Vec::new();
    for (to, cards) in &groups {
        wave13a::collect_planned_moves(state, you, cards, *to, &mut planned);
    }
    wave13a::collect_planned_moves(state, you, &rest, picking.rest, &mut planned);
    let (rest_to, op) = (picking.rest, picking.op);
    if let Some(pending) = super::answers::ask_commander_for_selection(
        state,
        res,
        AwaitingOp::PickEach(Box::new(picking)),
        &[],
        &planned,
    ) {
        return Some(pending);
    }
    if picked.is_empty() {
        super::remembered::note_captured_empty(res);
    } else {
        res.subject.note_captured_ids(&picked);
    }
    let entering: Vec<ObjectId> = groups
        .iter()
        .filter(|(to, _)| matches!(to, ChooseMove::Battlefield { .. }))
        .flat_map(|(_, cards)| cards.iter().copied())
        .collect();
    if entering.len() > 1 {
        state.entries.stage_simultaneous(&entering);
    }
    wave13a::move_groups_together(state, res, &groups, (rest_to, &rest), op)
}
