//! A finger's answer belongs to the question it was put down on.
//!
//! The answer that sends keeps its place at a phone's right thumb from one
//! question to the next, and a thumb is quick: a second tap meant for the
//! last question would answer the new one unread. So a touch answers a
//! question only if the finger came down some while after the question
//! appeared. A finger that was down before has to leave first.
//!
//! A mouse is not held up: its pointer is watched, and its *Pass* is pressed
//! many times over in one place on purpose.

use crate::{Duel, Interaction};
use baylee_client_core::interaction::DecisionId;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use std::time::Duration;

/// How long a question is up before a finger may answer it.
pub const UNREAD: Duration = Duration::from_millis(350);

/// Since when the question stands, and since when each finger is down.
#[derive(Resource, Default, Debug)]
pub struct AnswerGuard {
    question: Option<DecisionId>,
    since: Duration,
    /// The fingers that are down or have just left, and when they came.
    fingers: Vec<(u64, Duration)>,
}

impl AnswerGuard {
    fn asks(&mut self, question: Option<DecisionId>, now: Duration) {
        if self.question != question {
            self.question = question;
            self.since = now;
        }
    }

    fn comes_down(&mut self, finger: u64, now: Duration) {
        self.fingers.retain(|(id, _)| *id != finger);
        // Room for two hands; the oldest gives way.
        if self.fingers.len() >= 10 {
            self.fingers.remove(0);
        }
        self.fingers.push((finger, now));
    }

    /// Whether a press of `pointer` may answer the question that stands.
    #[must_use]
    pub fn hears(&self, pointer: PointerId) -> bool {
        let PointerId::Touch(finger) = pointer else {
            return true;
        };
        self.fingers
            .iter()
            .find(|(id, _)| *id == finger)
            .is_none_or(|(_, came)| *came >= self.since + UNREAD)
    }
}

/// Follows the question and the fingers, before any press is answered.
pub fn watch_the_question(
    time: Res<Time<Real>>,
    touches: Option<Res<Touches>>,
    duel: Res<Duel>,
    mut guard: ResMut<AnswerGuard>,
) {
    let now = time.elapsed();
    let question = duel.interaction.as_ref().and_then(Interaction::decision_id);
    if guard.question != question {
        guard.asks(question, now);
    }
    for touch in touches
        .iter()
        .flat_map(|touches| touches.iter_just_pressed())
    {
        guard.comes_down(touch.id(), now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn a_finger_answers_only_a_question_it_has_had_time_to_see() {
        let mut guard = AnswerGuard {
            since: ms(1000),
            ..default()
        };
        let finger = PointerId::Touch(3);
        guard.comes_down(3, ms(900));
        assert!(!guard.hears(finger), "it was down before the question");
        guard.comes_down(3, ms(1200));
        assert!(!guard.hears(finger), "too soon to have been read");
        guard.comes_down(3, ms(1350));
        assert!(guard.hears(finger));
    }

    #[test]
    fn a_mouse_is_never_held_up() {
        let guard = AnswerGuard {
            since: ms(1000),
            ..default()
        };
        assert!(guard.hears(PointerId::Mouse));
    }
}
