//! Additional stops on the priority windows the engine actually offers.
//! A match can veto a local automatic pass, never make a decision.
use super::{RailPhase, RailRow};
use baylee_core::ids::PlayerId;
use baylee_view::{PlayerView, StackItem, TargetRef};
use std::collections::BTreeSet;

/// A player can combine independent stops for the current game.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stop {
    /// Any priority step of this phase, on any turn.
    Phase(RailPhase),
    /// While this particular player is active.
    Turn(PlayerId),
    /// A spell is next on the stack.
    Spell,
    /// An activated or triggered ability is next.
    Ability,
    /// The top item explicitly targets the deciding player.
    Targeted,
}

/// Local to one duel, including a reconnect to that duel.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Stops(BTreeSet<Stop>);

impl Stops {
    /// Returns the number of enabled stops.
    #[must_use]
    pub fn count(&self) -> usize {
        self.0.len()
    }

    /// Whether this stop is enabled.
    #[must_use]
    pub fn has(&self, stop: Stop) -> bool {
        self.0.contains(&stop)
    }

    /// Set a specific value so a duplicated UI event is idempotent.
    pub fn set(&mut self, stop: Stop, enabled: bool) {
        if enabled {
            self.0.insert(stop);
        } else {
            self.0.remove(&stop);
        }
    }

    /// Test the current public facts, without retaining events or targeting
    /// information from a previous projection.
    #[must_use]
    pub fn holds(&self, view: &PlayerView) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let deciding = crate::decision::resource_player(view);
        if self.has(Stop::Phase(RailRow::current(view.phase, view.step).phase()))
            || (!view.is_active(deciding)
                && (self.has(Stop::Turn(view.active))
                    || view.active_partner.is_some_and(|p| self.has(Stop::Turn(p)))
                    || view
                        .archenemy()
                        .is_some_and(|t| t.active_members.iter().any(|p| self.has(Stop::Turn(p))))))
        {
            return true;
        }
        let Some(next) = view.stack.last() else {
            return false;
        };
        let kind = match next.stack_item {
            Some(StackItem::Spell) => self.has(Stop::Spell),
            Some(StackItem::Ability { .. }) => self.has(Stop::Ability),
            None => false,
        };
        kind || (self.has(Stop::Targeted) && next.targets.contains(&TargetRef::Player(deciding)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ViewBuilder, token};
    use baylee_view::Phase;

    #[test]
    fn priority_stops_are_per_game_and_per_active_player() {
        let mut stops = Stops::default();
        let mut view = ViewBuilder::new(3).build();
        let opponent = PlayerId::new(1);
        stops.set(Stop::Turn(opponent), true);
        stops.set(Stop::Turn(opponent), true);
        assert_eq!(stops.count(), 1);
        view.active = PlayerId::new(2);
        assert!(!stops.holds(&view));
        view.active = opponent;
        assert!(stops.holds(&view));
        assert!(!Stops::default().holds(&view));
        stops.set(Stop::Turn(opponent), false);
        stops.set(Stop::Phase(RailPhase::PostcombatMain), true);
        assert!(!stops.holds(&view));
        view.phase = Phase::SecondMain;
        assert!(stops.holds(&view));
    }

    #[test]
    fn priority_stops_recheck_the_top_event_and_its_actual_targets() {
        let mut stops = Stops::default();
        let mut spell = token(1, 1, "Spell", 0, 0);
        spell.stack_item = Some(StackItem::Spell);
        spell.targets.push(TargetRef::Player(PlayerId::new(0)));
        let mut trigger = token(2, 1, "Trigger", 0, 0);
        trigger.stack_item = Some(StackItem::Ability {
            source: spell.id,
            text: None,
            token: None,
            rules: None,
            ability: None,
        });
        let mut view = ViewBuilder::new(2).with_stack(vec![spell, trigger]).build();
        stops.set(Stop::Targeted, true);
        assert!(!stops.holds(&view));
        stops.set(Stop::Ability, true);
        assert!(stops.holds(&view));
        view.stack.pop();
        assert!(stops.holds(&view));
        view.stack[0].targets.clear();
        assert!(!stops.holds(&view));
        stops.set(Stop::Spell, true);
        assert!(stops.holds(&view));
        view.stack.clear();
        assert!(!stops.holds(&view));
    }
}
