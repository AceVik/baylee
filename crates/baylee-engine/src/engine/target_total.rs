//! Announcing targets whose total is limited, one target at a time.
//!
//! "Any number of target creature cards with total power 10 or less" is one
//! instance of "target" (CR 601.2c), and which card may still be chosen
//! depends on what is chosen already. Each question therefore asks for one
//! more target and offers only what still fits, so every answer to it is legal
//! and nobody has to add anything up; answering with none ends the group.
//! Every group within the limit can be named this way: whatever counts below
//! zero always fits and makes room for the rest.
//!
//! The question itself is the ordinary one its site asks. The site takes the
//! limit with [`Engine::limit_total`] before it looks at how much there is to
//! offer, and hands it back with [`Engine::begin_total`] once it has asked;
//! [`Engine::answer_total`] gives the site's continuation the whole group.

use baylee_cards_dsl::{TargetMeasure, TargetReq};
use smallvec::SmallVec;

use super::{CardLookup, Engine, ObjectId, Pending};
use crate::eval::target_total::{event_amount, limit, weight};
use crate::state::GameState;

/// A group of targets being chosen under a limit.
#[derive(Clone, Debug, Hash)]
pub(super) struct TargetTotal {
    of: TargetMeasure,
    most: i64,
    /// How many targets there may be.
    count: u32,
    chosen: SmallVec<[ObjectId; 4]>,
    /// The candidates not chosen, those that do not fit now included.
    rest: Vec<ObjectId>,
}

impl TargetTotal {
    fn fitting(&self, state: &GameState) -> Vec<ObjectId> {
        if self.chosen.len() as u64 >= u64::from(self.count) {
            return Vec::new();
        }
        let sum = self.chosen.iter().map(|id| weight(state, self.of, *id));
        let left = self.most - sum.sum::<i64>();
        let fits = |id: &ObjectId| weight(state, self.of, *id) <= left;
        self.rest.iter().copied().filter(fits).collect()
    }

    fn choose(&mut self, id: ObjectId) {
        self.chosen.push(id);
        self.rest.retain(|other| *other != id);
    }

    /// Forgets the objects that left the game with a player.
    pub(super) fn retain(&mut self, here: impl Fn(&ObjectId) -> bool) {
        self.chosen.retain(|id| here(id));
        self.rest.retain(&here);
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// The limit of `req` on up to `max` of `options`, which keep only what
    /// can be chosen first. `None` where the requirement has none.
    pub(super) fn limit_total(
        &self,
        req: TargetReq,
        x: u32,
        event_amount: Option<u32>,
        max: u32,
        options: &mut Vec<ObjectId>,
    ) -> Option<Box<TargetTotal>> {
        let (of, most) = req.total_at_most()?;
        let total = TargetTotal {
            of,
            most: limit(most, x, event_amount),
            count: max,
            chosen: SmallVec::new(),
            rest: std::mem::take(options),
        };
        *options = total.fitting(&self.state);
        Some(Box::new(total))
    }

    /// [`Self::limit_total`] for a later instance of "target" of the triggered
    /// ability `on_stack`.
    pub(super) fn limit_total_on_stack(
        &self,
        on_stack: ObjectId,
        req: TargetReq,
        max: u32,
        options: &mut Vec<ObjectId>,
    ) -> Option<Box<TargetTotal>> {
        let obj = self.state.object(on_stack)?;
        self.limit_total(req, obj.x_value, event_amount(obj), max, options)
    }

    /// Turns the target question just asked into the first of a limited group.
    pub(super) fn begin_total(&mut self, total: Option<Box<TargetTotal>>) {
        let Some(total) = total else {
            return;
        };
        let Pending::ChooseTargets { max, .. } = &mut self.pending else {
            unreachable!("a limited group begins with its target question");
        };
        *max = 1;
        self.target_total = Some(total);
    }

    /// Takes the answer `named` to a target question. `None` when the group
    /// goes on with another one, which is then pending; the whole group once
    /// it is complete, and `named` itself where no total is limited.
    pub(super) fn answer_total(&mut self, named: Vec<ObjectId>) -> Option<Vec<ObjectId>> {
        let Some(mut total) = self.target_total.take() else {
            return Some(named);
        };
        let Some(&id) = named.first() else {
            return Some(total.chosen.into_vec());
        };
        total.choose(id);
        let next = total.fitting(&self.state);
        if next.is_empty() {
            return Some(total.chosen.into_vec());
        }
        let Pending::ChooseTargets { options, .. } = &mut self.pending else {
            unreachable!("a limited group is answered at its target question");
        };
        *options = next;
        self.target_total = Some(total);
        self.awaiting_answer = true;
        None
    }
}
