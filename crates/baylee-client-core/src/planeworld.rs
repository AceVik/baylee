//! Public information on the plane. The command zone decides which world is
//! visible. Only a fresh log entry can animate the passage or throw a die.
use crate::Phrase;
use baylee_cards_dsl::SpecialActionCost;
use baylee_core::{ids::PlayerId, planar::PlanarFace, types::TypeSet};
use baylee_engine::choice::{GrantedActionKind, GrantedActionOffer};
use baylee_view::{LogEntry, LogEvent, PlayerView, PublicObject};

/// A plane has a plate of its own instead of a command pile (CR 311.2).
#[must_use]
pub fn on_plate(object: &PublicObject) -> bool {
    object.types.contains(TypeSet::PLANE) && object.card.is_some() && !object.status.is_face_down()
}

/// The controller is the object's, even if the active player has left.
#[must_use]
pub fn plane(view: &PlayerView) -> Option<&PublicObject> {
    view.command.iter().flatten().find(|o| on_plate(o))
}

/// Whether this grant belongs on the die.
#[must_use]
pub fn is_roll(offer: &GrantedActionOffer) -> bool {
    matches!(offer.effect, GrantedActionKind::RollPlanarDie)
}

/// Read the price from the actor's current offer. In a team each head
/// has its own cost. An effect that rolled the die never adds to it.
#[must_use]
pub fn price(offer: &GrantedActionOffer) -> Option<u32> {
    match offer.cost {
        SpecialActionCost::Mana(cost) if is_roll(offer) => Some(cost.generic_total()),
        _ => None,
    }
}

/// A result already decided by the engine (CR 901.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roll {
    /// Who rolled, which need not be the planar controller.
    pub player: PlayerId,
    /// The public result. A blank has no numerical value.
    pub face: PlanarFace,
}

/// The same name on the badge, sheet and log.
#[must_use]
pub const fn face_name(face: PlanarFace) -> Phrase {
    match face {
        PlanarFace::Blank => Phrase::PlaneFaceBlank,
        PlanarFace::Chaos => Phrase::PlaneFaceChaos,
        PlanarFace::Planeswalk => Phrase::PlaneFaceWalk,
    }
}

/// Everything a replay seek forgets about the old plane.
#[derive(Default, Debug)]
pub struct Planes {
    /// The reader has opened the full sheet.
    pub open: bool,
    /// Newest first. A retelling restores these without throwing.
    pub rolls: [Option<Roll>; 3],
    /// Face-down cards in the shared planar deck, when the host reports it.
    pub remaining: Option<u32>,
    badge: f32,
    start_fade: f32,
    travel: Option<f32>,
}

impl Planes {
    /// Hear only the lines the log book actually appended.
    pub fn hear(&mut self, new: &[LogEntry], live: bool, mut throw: impl FnMut(Roll)) {
        for entry in new {
            match entry.event {
                LogEvent::PlanarDieRolled { player, face } => {
                    let roll = Roll { player, face };
                    for _ in 0..entry.repeat.clamp(1, 3) {
                        self.rolls.rotate_right(1);
                        self.rolls[0] = Some(roll);
                    }
                    if live {
                        self.badge = 4.0;
                        throw(roll);
                    }
                }
                LogEvent::Planeswalked {
                    first, remaining, ..
                } => {
                    self.remaining = remaining;
                    self.arrive(live && !first);
                }
                _ => {}
            }
        }
    }

    /// A second planeswalk picks up the mats where the first left them.
    pub fn arrive(&mut self, animate: bool) {
        self.open = false;
        self.start_fade = self.passage().1;
        self.travel = animate.then_some(0.);
    }

    /// The most recent live face stays marked for four seconds.
    #[must_use]
    pub fn badge(&self) -> Option<Roll> {
        self.rolls[0].filter(|_| self.badge > 0.0)
    }

    /// Age the result and the passage on the scene clock. The still must
    /// be ready before a transition can uncover it.
    pub fn tick(&mut self, seconds: f32, reduce_motion: bool, ready: bool) {
        self.badge = (self.badge - seconds).max(0.0);
        if let Some(age) = &mut self.travel {
            if ready {
                *age += seconds;
            }
            if reduce_motion || *age >= 2.0 {
                self.travel = None;
            }
        }
    }

    /// Radius of the front (1.2 s), and fraction of the print to fade out
    /// (two seconds including its return). No passage means a cut.
    #[must_use]
    pub fn passage(&self) -> (f32, f32) {
        let Some(t) = self.travel else {
            return (1.0, 0.0);
        };
        let ease = |v: f32| {
            let x = v.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let fade = self.start_fade + (1. - self.start_fade) * ease(t / 0.32);
        (ease(t / 1.2), fade * ease((2.0 - t) / 0.55))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use baylee_cards_dsl::SpecialActionTiming;
    use baylee_core::{
        ids::{DamageSourceRef, GrantedActionId, ObjectId},
        mana::ManaCost,
    };

    pub(crate) fn offer(cost: u32) -> GrantedActionOffer {
        GrantedActionOffer {
            id: GrantedActionId::PLANAR_ROLL,
            source: DamageSourceRef {
                object: ObjectId::new(4, 0),
                version: 0,
            },
            ability: None,
            timing: SpecialActionTiming::Priority,
            cost: SpecialActionCost::Mana(ManaCost::from_symbol_generic(cost)),
            effect: GrantedActionKind::RollPlanarDie,
        }
    }

    #[test]
    fn only_the_menu_grants_have_digits() {
        let mut other = offer(1);
        other.effect = GrantedActionKind::CancelDelayedLifeLoss { amount: 2 };
        assert_eq!(price(&other), None);
        for amount in [0, 1, 7] {
            let roll = offer(amount);
            assert_eq!(price(&roll), Some(amount));
            assert!(crate::granted::menu(std::slice::from_ref(&roll)).is_empty());
            for offers in [[roll.clone(), other.clone()], [other.clone(), roll]] {
                assert_eq!(
                    &*crate::granted::menu(&offers),
                    std::slice::from_ref(&other)
                );
            }
        }
    }

    fn line(event: LogEvent) -> LogEntry {
        LogEntry {
            event,
            turn: 1,
            repeat: 1,
            at: 0,
            phase: None,
            step: None,
        }
    }

    #[test]
    fn a_replay_jump_cuts_the_world_and_restores_the_rolls() {
        let player = PlayerId::new(2);
        let mut entries = PlanarFace::ALL
            .map(|face| line(LogEvent::PlanarDieRolled { player, face }))
            .to_vec();
        entries.push(line(LogEvent::Planeswalked {
            player,
            plane: baylee_view::LogObject::Hidden,
            first: false,
            remaining: Some(39),
        }));
        let mut planes = Planes::default();
        let mut thrown = Vec::new();
        planes.hear(&entries, true, |roll| thrown.push(roll.face));
        assert_eq!(thrown, PlanarFace::ALL);
        assert!(planes.badge().is_some());
        planes.tick(1.0, false, true);
        let (radius, fade) = planes.passage();
        assert!(radius > 0.0 && radius < 1.0 && fade > 0.99);
        planes.tick(1.0, false, true);
        assert_eq!(planes.passage(), (1.0, 0.0));
        planes.tick(2.0, false, true);
        assert_eq!(planes.badge(), None);
        let mut retold = Planes::default();
        retold.hear(&entries, false, |_| panic!("throw on a jump"));
        assert_eq!(retold.rolls, planes.rolls);
        assert_eq!(retold.badge(), None);
        assert_eq!(retold.passage(), (1.0, 0.0));
    }

    #[test]
    fn a_second_passage_does_not_flash_the_mats_or_wait_for_a_movie() {
        let mut planes = Planes::default();
        planes.arrive(true);
        planes.tick(0.68, false, true);
        let fade = planes.passage().1;
        planes.arrive(true);
        planes.tick(0.25, false, false);
        assert_eq!(planes.passage(), (0., fade));
        planes.tick(1.2, false, true);
        assert_eq!(planes.passage(), (1., 1.));
        planes.tick(0.8, false, true);
        assert_eq!(planes.passage(), (1., 0.));
    }

    #[test]
    fn reduced_motion_cuts_the_passage() {
        let mut planes = Planes {
            travel: Some(0.1),
            ..Planes::default()
        };
        planes.tick(0.01, true, false);
        assert_eq!(planes.passage(), (1.0, 0.0));
    }
}
