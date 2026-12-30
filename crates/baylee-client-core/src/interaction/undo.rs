//! One step per local gesture, including a whole pile or a bulk declaration.
//! Never remember an accepted answer or a previous question. In particular
//! no redraw, focus change, hover or page turn consumes an undo step.

use super::{Arrangement, Defender, Interaction, Mode, ObjectId, Pending, Pick, Row};
use std::collections::VecDeque;

/// Drawer command, outside option, filter, pagination and pile indices.
pub const UNDO: usize = usize::MAX - 301;

#[derive(Clone, Debug)]
enum Draft {
    Attacks(Vec<(ObjectId, Defender)>, usize, super::attack::Lead),
    Blocks(Vec<(ObjectId, ObjectId)>, usize),
    Targets(Vec<Pick>, usize),
    Number(u32),
    Order(Box<Arrangement>),
}

impl Draft {
    fn before(i: &Interaction) -> Option<Self> {
        match &i.mode {
            Mode::Attackers {
                pairs, focus, lead, ..
            } => Some(Self::Attacks(pairs.clone(), *focus, lead.clone())),
            Mode::Blockers { pairs, focus, .. } => Some(Self::Blocks(pairs.clone(), *focus)),
            Mode::Objects { focus, .. } => Some(Self::Targets(i.picks.clone(), *focus)),
            Mode::Number { .. } => Some(Self::Number(i.number)),
            Mode::Arrange(order) => Some(Self::Order(Box::new(order.clone()))),
            _ => None,
        }
    }

    fn changed(&self, i: &Interaction) -> bool {
        match (self, &i.mode) {
            (Self::Attacks(old, _, _), Mode::Attackers { pairs, .. }) => old != pairs,
            (Self::Blocks(old, _), Mode::Blockers { pairs, .. }) => old != pairs,
            (Self::Targets(old, _), Mode::Objects { .. }) => old != &i.picks,
            (Self::Number(old), Mode::Number { .. }) => *old != i.number,
            (Self::Order(old), Mode::Arrange(order)) => !old.lies_as(order),
            _ => false,
        }
    }

    fn size(&self) -> usize {
        match self {
            Self::Attacks(pairs, _, _) => pairs.len(),
            Self::Blocks(pairs, _) => pairs.len(),
            Self::Targets(picks, _) => picks.len(),
            Self::Number(_) => 1,
            Self::Order(order) => order.dealt().len(),
        }
    }
}

/// Keep at least the last edit even on enormous boards, but never a
/// quadratic growth of token lists or copies of the engine's options.
#[derive(Clone, Default, Debug)]
pub(super) struct History {
    steps: VecDeque<Draft>,
    /// How the order lay when the card was taken along that is on its way
    /// still: all of its way is one step.
    carried: Option<Box<Arrangement>>,
}

impl History {
    fn push(&mut self, draft: Draft) {
        self.steps.push_back(draft);
        let mut size = self.steps.iter().map(Draft::size).sum::<usize>();
        while self.steps.len() > 32 || (self.steps.len() > 1 && size > 4096) {
            if let Some(old) = self.steps.pop_front() {
                size -= old.size();
            }
        }
    }
}

impl Interaction {
    pub(super) fn edit<T>(&mut self, apply: impl FnOnce(&mut Self) -> T) -> T {
        let before = Draft::before(self);
        let outcome = apply(self);
        if self.history.carried.is_none()
            && let Some(draft) = before.filter(|old| old.changed(self))
        {
            self.history.push(draft);
        }
        outcome
    }

    /// Reserve the same room for Undo before and after the first edit.
    #[must_use]
    pub fn has_draft_undo(&self) -> bool {
        match self.mode {
            Mode::Objects { .. } => matches!(
                self.pending,
                Pending::ChooseTargets { .. } | Pending::DiscardChoice { .. }
            ),
            Mode::Attackers { .. } | Mode::Blockers { .. } | Mode::Number { .. } => true,
            _ => false,
        }
    }

    /// Whether a local change can be reverted in this very question.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.history.steps.is_empty()
    }

    /// Restore the previous draft and its aim. Never emits a player action.
    pub fn undo_last_edit(&mut self) -> bool {
        // Nothing goes back under a card that is on its way.
        if self.history.carried.is_some() {
            return false;
        }
        match (self.history.steps.pop_back(), &mut self.mode) {
            (
                Some(Draft::Attacks(old, aim, followers)),
                Mode::Attackers {
                    pairs, focus, lead, ..
                },
            ) => {
                *pairs = old;
                *focus = aim;
                *lead = followers;
            }
            (Some(Draft::Blocks(old, aim)), Mode::Blockers { pairs, focus, .. }) => {
                *pairs = old;
                *focus = aim;
            }
            (Some(Draft::Targets(old, aim)), Mode::Objects { focus, .. }) => {
                self.picks = old;
                *focus = aim;
            }
            (Some(Draft::Number(old)), Mode::Number { .. }) => self.number = old,
            (Some(Draft::Order(mut old)), Mode::Arrange(order)) => {
                old.put_down();
                *order = *old;
            }
            _ => return false,
        }
        true
    }

    /// Takes a card of an order along, whatever was held before. Whether it
    /// comes.
    ///
    /// From here on the order goes with it ([`Self::carry_to`]), so that what
    /// is seen while it is carried is what letting go leaves. All of its way
    /// is one step to undo, and [`Self::carry_home`] is as if it had never
    /// been taken.
    pub fn carry(&mut self, card: ObjectId) -> bool {
        let Mode::Arrange(order) = &mut self.mode else {
            return false;
        };
        if order.slot(card).is_none() {
            return false;
        }
        order.put_down();
        self.history.carried = Some(Box::new(order.clone()));
        order.take_up(card);
        true
    }

    /// The card that is carried.
    #[must_use]
    pub fn carried(&self) -> Option<ObjectId> {
        self.history.carried.as_ref()?;
        self.arrangement()?.held()
    }

    /// Moves the carried card into `row` with `before` others ahead of it.
    /// Whether anything lies differently now: `false` for where it is, and
    /// for a row without room.
    pub fn carry_to(&mut self, row: Row, before: usize) -> bool {
        let Mode::Arrange(order) = &mut self.mode else {
            return false;
        };
        self.history.carried.is_some() && order.move_held(row, before)
    }

    /// Everything lies again as it did when the card was taken along, which is
    /// carried on. Whether that is any change.
    pub fn carry_home(&mut self) -> bool {
        let (Mode::Arrange(order), Some(before)) = (&mut self.mode, &self.history.carried) else {
            return false;
        };
        if before.lies_as(order) {
            return false;
        }
        let held = order.held();
        order.clone_from(before);
        if let Some(held) = held {
            order.take_up(held);
        }
        true
    }

    /// Lets go of the carried card where it lies now.
    pub fn carry_ends(&mut self) {
        let Some(before) = self.history.carried.take() else {
            return;
        };
        let Mode::Arrange(order) = &mut self.mode else {
            return;
        };
        order.put_down();
        if !before.lies_as(order) {
            self.history.push(Draft::Order(before));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::{AttackOption, NumberPrompt, PlayerId, TargetPrompt};

    fn id(n: u32) -> ObjectId {
        ObjectId::new(n, 0)
    }

    #[test]
    fn edits_are_atomic_ordered_and_bound_to_one_question() {
        let player = PlayerId::new(0);
        let options: Vec<_> = (1..=100).map(id).collect();
        let pending = Pending::ChooseTargets {
            player,
            options: options.clone(),
            player_options: vec![player],
            min: 1,
            max: 101,
            reason: TargetPrompt::Targets,
        };
        let mut i = Interaction::new(pending.clone(), player);
        i.toggle_player(player);
        i.toggle_all(&options);
        assert_eq!(i.pick_count(), 101);
        let all = i.picks().to_vec();
        i.toggle_group(&options);
        i.toggle(id(555));
        assert!(i.undo_last_edit());
        assert_eq!(i.picks(), all);
        assert!(i.undo_last_edit());
        assert_eq!(i.picks(), &[Pick::Seat(player)]);
        let mut answered = Interaction::new_keeping(pending.clone(), player, Some(&i));
        assert!(answered.can_undo(), "asked again, it is the same question");
        answered.mark_sent();
        assert!(!Interaction::new_keeping(pending, player, Some(&answered)).can_undo());
        assert!(i.undo_last_edit());
        assert!(!i.undo_last_edit());
    }

    #[test]
    fn one_bulk_edit_preserves_the_previous_defender_and_aim() {
        let player = PlayerId::new(0);
        let walker = Defender::Planeswalker(id(101));
        let mut i = Interaction::new(
            Pending::ChooseAttackers {
                player,
                attackers: (1..=100).map(id).collect(),
                defenders: vec![Defender::Player(PlayerId::new(1)), walker],
                required: vec![],
                alone: vec![],
                minimum_required: None,
                limits: vec![],
            },
            player,
        );
        i.toggle(id(1));
        let before = i.assignments();
        i.edit_attack(AttackOption::Aim(walker));
        i.edit_attack(AttackOption::AddRemaining);
        i.cancel();
        assert!(i.undo_last_edit());
        assert_eq!(i.declared(), 100);
        assert!(i.undo_last_edit());
        assert_eq!(i.assignments(), before);
        assert_eq!(
            i.combat_focus(),
            super::super::CombatFocus::Defender(walker)
        );
        assert!(i.undo_last_edit());
        assert_eq!(i.declared(), 0);
        assert!(!i.can_undo());
    }

    /// A card taken up has changed nothing yet; one put elsewhere has.
    #[test]
    fn an_order_goes_back_step_by_step() {
        use crate::arrange::{Nudge, Row};
        use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
        let player = PlayerId::new(0);
        let cards: Vec<_> = (1..=3).map(id).collect();
        let mut i = Interaction::new(
            Pending::Arrange {
                player,
                cards: cards.clone(),
                piles: vec![
                    ArrangePile::up_to(ArrangePlace::LibraryTop, 3),
                    ArrangePile::up_to(ArrangePlace::LibraryBottom, 3),
                ],
                prompt: ArrangePrompt::Scry,
            },
            player,
        );
        let top = |i: &Interaction| i.arrangement().unwrap().cards(Row::Pile(0)).to_vec();
        i.toggle(cards[0]);
        assert!(!i.can_undo());
        assert!(i.place_held(Row::Pile(1)));
        i.toggle(cards[2]);
        assert!(i.nudge(Nudge::Earlier));
        assert_eq!(top(&i), [cards[2], cards[1]]);
        assert!(i.undo_last_edit());
        assert_eq!(top(&i), [cards[1], cards[2]]);
        assert_eq!(i.arrangement().unwrap().held(), None);
        assert!(i.undo_last_edit());
        assert_eq!(top(&i), cards);
        assert!(!i.can_undo());
    }

    /// The order goes along with a carried card, and the whole way is one
    /// step; carried home it was never taken.
    #[test]
    fn a_carried_card_is_one_step_however_far_it_went() {
        use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
        let player = PlayerId::new(0);
        let cards: Vec<_> = (1..=3).map(id).collect();
        let mut i = Interaction::new(
            Pending::Arrange {
                player,
                cards: cards.clone(),
                piles: vec![
                    ArrangePile::up_to(ArrangePlace::LibraryTop, 3),
                    ArrangePile::up_to(ArrangePlace::LibraryBottom, 1),
                ],
                prompt: ArrangePrompt::Scry,
            },
            player,
        );
        let (top, bottom) = (Row::Pile(0), Row::Pile(1));
        let lies = |i: &Interaction, row| i.arrangement().unwrap().cards(row).to_vec();
        assert!(!i.carry_to(top, 1), "nothing is carried");
        assert!(!i.carry(id(9)), "no card of this order");
        assert!(i.carry(cards[0]));
        assert_eq!(i.carried(), Some(cards[0]));
        assert!(!i.carry_to(top, 0), "it lies there");
        assert!(i.carry_to(top, 1) && i.carry_to(top, 2) && i.carry_to(bottom, 0));
        assert_eq!(lies(&i, top), [cards[1], cards[2]]);
        assert!(!i.undo_last_edit(), "not while it is on its way");
        assert!(i.carry_home() && !i.carry_home());
        assert_eq!(
            (lies(&i, top), i.carried()),
            (cards.clone(), Some(cards[0]))
        );
        i.carry_ends();
        assert!(!i.can_undo() && i.carried().is_none());

        assert!(i.carry(cards[1]) && i.carry_to(top, 0) && i.carry_to(bottom, 0));
        i.carry_ends();
        assert_eq!(i.arrangement().unwrap().held(), None);
        assert!(i.carry(cards[0]));
        assert!(!i.carry_to(bottom, 0), "there is room for one");
        i.carry_ends();
        assert!(i.undo_last_edit(), "all of the way");
        assert_eq!(lies(&i, top), cards);
        assert!(!i.can_undo(), "and a card that went nowhere is none");
    }

    #[test]
    fn a_changed_mana_cap_never_undoes_to_an_unpayable_value() {
        let player = PlayerId::new(0);
        let mut i = Interaction::new(
            Pending::ChooseNumber {
                player,
                min: 0,
                max: 10,
                reason: NumberPrompt::X,
            },
            player,
        );
        i.set_number(9);
        i.set_number(8);
        assert!(i.undo_last_edit());
        assert_eq!(i.number(), 9);
        i.append_digit(4);
        assert_eq!(i.number(), 4);
        assert!(i.undo_last_edit());
        assert_eq!(i.number(), 9);
        i.cap_number(3);
        assert_eq!(i.number(), 3);
        assert!(!i.can_undo());
    }
}
