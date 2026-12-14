//! Short, independent music dips. Retriggering starts from the level already
//! reached. Overlaps use the deepest active dip, never a product of dips.
use baylee_client_core::cue::Cue;
use bevy::prelude::*;

/// Music sidechain driven only by audible gameplay events.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Duck {
    alert: Envelope,
    impact: Envelope,
    ending: Envelope,
}

impl Duck {
    /// Ask for space in the soundtrack. Turning down a group also reduces
    /// how far it dips the music. Master gain affects both sides equally.
    pub(super) fn hear(&mut self, cue: Cue, strength: f32) {
        match cue {
            Cue::YourMove | Cue::Refused | Cue::ClockLow => {
                self.alert.trigger(strength, 0.21);
            }
            Cue::FirstStrike
            | Cue::CombatStrike
            | Cue::MyLifeLost
            | Cue::MyLifeGained
            | Cue::Countered => {
                self.impact.trigger(strength, 0.19);
            }
            Cue::GameWon | Cue::GameLost | Cue::GameDrawn => {
                self.ending.trigger(strength, 0.62);
            }
            _ => {}
        }
    }

    /// Advance by elapsed real seconds and return the music gain multiplier.
    pub fn advance(&mut self, dt: f32) -> f32 {
        let alert = self.alert.advance(dt, 0.03, 0.40) * 0.50;
        let impact = self.impact.advance(dt, 0.04, 0.38) * 0.28;
        let ending = self.ending.advance(dt, 0.05, 0.78) * 0.39;
        1.0 - alert.max(impact).max(ending)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Envelope {
    remaining: f32,
    depth: f32,
    target: f32,
}

impl Envelope {
    fn trigger(&mut self, strength: f32, hold: f32) {
        self.remaining = hold;
        self.target = self.target.max(strength.clamp(0.0, 1.0));
    }

    fn advance(&mut self, dt: f32, attack: f32, release: f32) -> f32 {
        let down = self.remaining.min(dt);
        self.remaining -= down;
        if down > 0.0 {
            self.depth = (self.depth + down / attack).min(self.target.max(self.depth));
        }
        if self.remaining <= 0.0 {
            self.target = 0.0;
            self.depth = (self.depth - (dt - down) / release).max(0.0);
        }
        self.depth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_still_ducks_six_db_in_thirty_ms_and_recovers_in_four_hundred() {
        let mut duck = Duck::default();
        duck.hear(Cue::YourMove, 1.0);
        assert!((duck.advance(0.0) - 1.0).abs() < 1e-6);
        assert!((duck.advance(0.03) - 0.5).abs() < 1e-6);
        assert!((duck.advance(0.07) - 0.5).abs() < 1e-6);
        let gain = duck.advance(0.3);
        assert!(gain > 0.5 && gain < 1.0);
        assert!((duck.advance(0.3) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn overlaps_hold_the_floor_and_a_long_frame_recovers_without_a_stale_dip() {
        let mut duck = Duck::default();
        assert!((duck.advance(0.06) - 1.0).abs() < 1e-6);
        duck.hear(Cue::ClockLow, 1.0);
        assert!((duck.advance(0.04) - 0.5).abs() < 1e-6);
        duck.hear(Cue::FirstStrike, 1.0);
        duck.hear(Cue::GameLost, 1.0);
        duck.hear(Cue::ClockLow, 1.0);
        assert!((duck.advance(0.02) - 0.5).abs() < 1e-6);
        assert!((duck.advance(0.45) - 0.61).abs() < 1e-6);
        assert!((duck.advance(5.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_depth_follows_the_group_and_routine_events_leave_the_music_alone() {
        let mut duck = Duck::default();
        for cue in [
            Cue::CardDrawn,
            Cue::TurnPassed,
            Cue::LandPlayed,
            Cue::SpellCast,
        ] {
            duck.hear(cue, 1.0);
        }
        assert!((duck.advance(0.10) - 1.0).abs() < 1e-6);
        duck.hear(Cue::CombatStrike, 0.25);
        assert!((duck.advance(0.08) - 0.93).abs() < 1e-6);
        duck.hear(Cue::MyLifeLost, 1.0);
        assert!((duck.advance(0.09) - 0.72).abs() < 1e-6);
    }
}
