//! Standing answers scoped to a single game or the signed-in account.
//! Only an explicit change to a saved rule needs a preferences write.

use super::{AbilityOrder, ability_order, set_ability_order};
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::StandingAnswer;

/// One edit on a stack item's policy. Passing priority and answering an
/// optional question are independent, even when their duration changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    /// Keep a rule beyond this game, or move it back into this game only.
    Remember(bool),
    /// Toggle yielding priority when this ability is on top.
    TogglePass,
    /// Answer optional questions automatically, or ask the player again.
    Answer(Option<StandingAnswer>),
}

/// Per-duel state. Neither this type nor its game-only answers are serialized.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct GameOrders {
    local: Vec<AbilityOrder>,
    /// The player may pick a duration before choosing an answer.
    remember: std::collections::BTreeSet<AbilityRef>,
}

impl GameOrders {
    /// The active rules for this table. Reading them allocates nothing.
    pub fn active<'a>(
        &'a self,
        saved: &'a [AbilityOrder],
    ) -> impl Iterator<Item = &'a AbilityOrder> {
        saved
            .iter()
            .filter(move |order| {
                self.local
                    .binary_search_by_key(&order.ability, |local| local.ability)
                    .is_err()
            })
            .chain(&self.local)
    }

    /// Effective rule and whether it is intended for future games too.
    #[must_use]
    pub fn current(&self, saved: &[AbilityOrder], ability: AbilityRef) -> (AbilityOrder, bool) {
        if let Some(local) = self.local.iter().find(|order| order.ability == ability) {
            return (*local, false);
        }
        let order = ability_order(saved, ability);
        let remember = self.remember.contains(&ability) || order != AbilityOrder::manual(ability);
        (order, remember)
    }

    /// Apply a click and return the account update, if any. Switching duration
    /// moves the same rule, so the engine never briefly sees the opposite one.
    #[must_use]
    pub fn edit(
        &mut self,
        saved: &[AbilityOrder],
        ability: AbilityRef,
        edit: Edit,
    ) -> Option<AbilityOrder> {
        let (mut order, mut remember) = self.current(saved, ability);
        match edit {
            Edit::Remember(value) => remember = value,
            Edit::TogglePass => order.pass = !order.pass,
            Edit::Answer(answer) => order.answer = answer,
        }
        let manual = AbilityOrder::manual(ability);
        let update = if remember {
            self.remember.insert(ability);
            set_ability_order(&mut self.local, manual);
            order
        } else {
            self.remember.remove(&ability);
            set_ability_order(&mut self.local, order);
            manual
        };
        (ability_order(saved, ability) != update).then_some(update)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::CardIndex;

    #[test]
    fn stack_order_duration_moves_exactly_one_rule_and_keeps_both_choices() {
        let card = CardIndex::new(1);
        let a = AbilityRef::new(card, 0);
        let b = AbilityRef::new(card, 1);
        let other = AbilityOrder {
            pass: true,
            ..AbilityOrder::manual(b)
        };
        let mut saved = vec![other];
        let mut game = GameOrders::default();
        assert_eq!(game.edit(&saved, a, Edit::TogglePass), None);
        assert_eq!(
            game.edit(&saved, a, Edit::Answer(Some(StandingAnswer::No))),
            None
        );
        let wanted = AbilityOrder {
            ability: a,
            pass: true,
            answer: Some(StandingAnswer::No),
        };
        assert_eq!(game.current(&saved, a), (wanted, false));
        assert_eq!(
            GameOrders::default().current(&saved, a),
            (AbilityOrder::manual(a), false)
        );
        let save = game.edit(&saved, a, Edit::Remember(true)).unwrap();
        set_ability_order(&mut saved, save);
        assert_eq!(game.active(&saved).count(), 2);
        assert_eq!(GameOrders::default().current(&saved, a), (wanted, true));
        let clear = game.edit(&saved, a, Edit::Remember(false)).unwrap();
        set_ability_order(&mut saved, clear);
        assert_eq!(game.current(&saved, a), (wanted, false));
        assert_eq!(saved, [other]);
        assert_eq!(game.edit(&saved, a, Edit::Answer(None)), None);
        assert!(game.current(&saved, a).0.pass);
        assert_eq!(game.edit(&saved, a, Edit::TogglePass), None);
        assert_eq!(game.active(&saved).copied().collect::<Vec<_>>(), [other]);
    }

    #[test]
    fn stack_order_duration_can_be_chosen_before_a_decision() {
        let mut game = GameOrders::default();
        let ability = AbilityRef::new(CardIndex::new(2), 1);
        assert_eq!(game.edit(&[], ability, Edit::Remember(true)), None);
        assert!(game.current(&[], ability).1);
        let saved = game
            .edit(&[], ability, Edit::Answer(Some(StandingAnswer::Yes)))
            .unwrap();
        assert!(!saved.pass);
        assert_eq!(saved.answer, Some(StandingAnswer::Yes));
    }
}
