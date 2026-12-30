//! How fast the table shows a turn's steps (owner, 29.10.2026: "phase
//! transitions at the table should be smooth, good-looking animations, and
//! slower, so a person can follow what happened").
//!
//! The engine moves through the steps as fast as the seats pass, and when
//! the house or a standing order passes, three steps go by between two
//! frames: the seat bars' light jumped from the upkeep to the end of combat
//! and nobody saw the turn go round. The bars now draw the step this pace
//! shows rather than the view's. Every step the views passed through is
//! held for at least [`STEP_HOLD`] before the next is shown, so the light
//! walks the row a step at a time; only steps a view stood in are shown, so
//! it never passes through a step the game skipped (CR 508.8).
//!
//! It never stands in the way of an answer: when this seat is asked
//! something, the steps still waiting run by at [`CATCH_UP`] each, so the
//! light reaches the step asked about in a fraction of a second instead of
//! jumping there (in another seat's turn a seat is asked at most steps, and
//! a jump each time was the cut this was written to end; recorded
//! 30.10.2026). Reduced motion goes straight to where the game is. And it
//! never falls far behind: past [`MAX_BEHIND`] waiting steps the oldest are
//! dropped, so a long run of passes is shown as its last few.
//!
//! # Who the table waits on
//!
//! The seat the game waits on moves faster still. Where every seat passes,
//! it goes to the house and back within a few frames at every step, and to
//! this seat for the frame its standing orders take to answer; the mats,
//! their glow and the dial's priority hand, which follow that seat, blinked
//! at every pass (owner, 09.12.2026: smooth, no flicker). [`WaitPace`] shows
//! a new seat only once the game has waited on it for [`WAIT_SETTLE`], so a
//! wait that is over before a person could see it is never drawn. A
//! question this seat must answer itself, still unanswered, is shown at
//! once: the table never lags behind a player's own turn to act. Reduced
//! motion keeps the settling, because it is what removes a flash, and a
//! flash is the last thing a player who asked for less motion wants.

use std::collections::VecDeque;

use baylee_core::ids::PlayerId;
use baylee_view::{Phase, Step};

use crate::automation::RailRow;

/// The least time one step is shown before the next, in seconds.
pub const STEP_HOLD: f32 = 0.6;

/// The least time one step is shown while this seat must answer.
pub const CATCH_UP: f32 = 0.15;

/// The most steps waiting to be shown; older ones are dropped.
pub const MAX_BEHIND: usize = 4;

/// One step of one turn, as the bars show it: the view's own words for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shown {
    /// The turn's number.
    pub turn: u32,
    /// Whose turn it is.
    pub active: PlayerId,
    /// Also active during that step, even if a later turn is queued.
    pub active_partner: Option<PlayerId>,
    /// The group at this step, before later passes or departures.
    pub archenemy: Option<baylee_view::ArchenemyTable>,
    /// The phase.
    pub phase: Phase,
    /// The step.
    pub step: Step,
}

impl Shown {
    /// The players who took this step.
    pub fn players(self) -> impl Iterator<Item = PlayerId> {
        std::iter::once(self.active)
            .chain(self.active_partner)
            .chain(
                self.archenemy
                    .into_iter()
                    .flat_map(|t| t.active_members.iter())
                    .filter(move |&p| p != self.active),
            )
    }

    /// The step as the bars' tiles name it.
    #[must_use]
    pub fn row(&self) -> RailRow {
        RailRow::current(self.phase, self.step)
    }
}

/// The step shown, and the steps waiting to be.
#[derive(Clone, Debug, Default)]
pub struct PhasePace {
    shown: Option<Shown>,
    waiting: VecDeque<Shown>,
    /// The clock when `shown` was last changed.
    at: f32,
}

impl PhasePace {
    /// What is shown, if anything has been.
    #[must_use]
    pub const fn shown(&self) -> Option<Shown> {
        self.shown
    }

    /// Takes the step the view stands in (`seen`), at `now` seconds, and
    /// moves on what is shown where it is time to. `asked` is whether this
    /// seat must answer something now, which holds each step only
    /// [`CATCH_UP`]; `still` is whether motion is reduced, which goes
    /// straight to `seen`. Whether what is shown changed.
    pub fn follow(&mut self, now: f32, seen: Shown, asked: bool, still: bool) -> bool {
        if self.waiting.back().copied().or(self.shown) != Some(seen) {
            self.waiting.push_back(seen);
        }
        while self.waiting.len() > MAX_BEHIND {
            self.waiting.pop_front();
        }
        if self.shown.is_none() || still {
            let Some(newest) = self.waiting.pop_back() else {
                return false;
            };
            self.waiting.clear();
            return self.show(now, newest);
        }
        let hold = if asked { CATCH_UP } else { STEP_HOLD };
        if now - self.at >= hold
            && let Some(next) = self.waiting.pop_front()
        {
            return self.show(now, next);
        }
        false
    }

    /// Whether steps are still waiting to be shown.
    #[must_use]
    pub fn behind(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Forgets everything: a new game, or a replay's jump.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn show(&mut self, now: f32, step: Shown) -> bool {
        let changed = self.shown != Some(step);
        self.shown = Some(step);
        self.at = now;
        changed
    }
}

/// How long the game must wait on a seat before the table shows it as the
/// seat waited on, in seconds.
///
/// Longer than the round trip of a pass (the house answers within a few
/// frames, a standing order within one, a gateway within a tenth of a
/// second or so) and short beside a person deciding something.
pub const WAIT_SETTLE: f32 = 0.25;

/// What the table shows the game waiting on ([`WaitPace::shown`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WaitShown {
    /// Nothing yet: the view's own word stands.
    #[default]
    Unsettled,
    /// The seat shown as waited on, or nobody.
    On(Option<PlayerId>),
}

/// The seat the table shows the game waiting on, settled ([`WAIT_SETTLE`]):
/// the module's second half.
#[derive(Clone, Debug, Default)]
pub struct WaitPace {
    /// What is shown.
    shown: WaitShown,
    /// Another seat the views have named, and since when.
    pending: Option<(Option<PlayerId>, f32)>,
    /// The turn the views were last in: a turn going backwards (a replay
    /// that went back, a new game) starts over.
    turn: u32,
}

impl WaitPace {
    /// The seat shown as waited on, once anything has been shown.
    #[must_use]
    pub const fn shown(&self) -> WaitShown {
        self.shown
    }

    /// Takes the seat the view waits on (`seen`) in `turn`, at `now`
    /// seconds, and shows it once the views have named it for
    /// [`WAIT_SETTLE`]. `at_once` shows it on this call: this seat must
    /// answer and has not, or the views name no one seat (several deciding
    /// their opening hands). Whether what is shown changed.
    pub fn follow(&mut self, now: f32, turn: u32, seen: Option<PlayerId>, at_once: bool) -> bool {
        if turn < self.turn {
            *self = Self::default();
        }
        self.turn = turn;
        if self.shown == WaitShown::Unsettled || at_once || self.shown == WaitShown::On(seen) {
            self.pending = None;
            return self.show(seen);
        }
        let since = match self.pending {
            Some((named, since)) if named == seen => since,
            _ => {
                self.pending = Some((seen, now));
                now
            }
        };
        if now - since >= WAIT_SETTLE {
            self.pending = None;
            return self.show(seen);
        }
        false
    }

    /// Whether a seat the views named is still waiting to be shown.
    #[must_use]
    pub const fn settling(&self) -> bool {
        self.pending.is_some()
    }

    fn show(&mut self, seen: Option<PlayerId>) -> bool {
        let changed = self.shown != WaitShown::On(seen);
        self.shown = WaitShown::On(seen);
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(row: RailRow) -> Shown {
        let (phase, step) = match row {
            RailRow::Untap => (Phase::Beginning, Step::Untap),
            RailRow::Upkeep => (Phase::Beginning, Step::Upkeep),
            RailRow::Draw => (Phase::Beginning, Step::Draw),
            RailRow::Main1 => (Phase::FirstMain, Step::Main),
            RailRow::CombatBegin => (Phase::Combat, Step::CombatBegin),
            RailRow::Attackers => (Phase::Combat, Step::DeclareAttackers),
            RailRow::Blockers => (Phase::Combat, Step::DeclareBlockers),
            RailRow::Damage => (Phase::Combat, Step::CombatDamage),
            RailRow::CombatEnd => (Phase::Combat, Step::CombatEnd),
            RailRow::Main2 => (Phase::SecondMain, Step::Main),
            RailRow::EndStep => (Phase::Ending, Step::End),
            RailRow::Cleanup => (Phase::Ending, Step::Cleanup),
        };
        let shown = Shown {
            turn: 3,
            active: PlayerId::new(1),
            active_partner: None,
            archenemy: None,
            phase,
            step,
        };
        assert_eq!(shown.row(), row, "the test's own table");
        shown
    }

    /// The house passes from the upkeep to the end of combat in one breath;
    /// the bars show each step a view stood in, one hold apart, and none
    /// the views did not.
    #[test]
    fn each_step_the_views_passed_is_held_before_the_next() {
        let mut pace = PhasePace::default();
        assert!(pace.follow(0.0, at(RailRow::Upkeep), false, false));
        for row in [RailRow::Draw, RailRow::Main1, RailRow::CombatBegin] {
            pace.follow(0.01, at(row), false, false);
        }
        assert_eq!(pace.shown(), Some(at(RailRow::Upkeep)), "nothing yet");
        let mut walked = Vec::new();
        let mut now = 0.0;
        while pace.behind() || walked.is_empty() {
            now += 0.05;
            if pace.follow(now, at(RailRow::CombatBegin), false, false) {
                walked.push((pace.shown().unwrap().row(), now));
            }
        }
        let rows: Vec<RailRow> = walked.iter().map(|(r, _)| *r).collect();
        assert_eq!(rows, [RailRow::Draw, RailRow::Main1, RailRow::CombatBegin]);
        for pair in walked.windows(2) {
            assert!(pair[1].1 - pair[0].1 >= STEP_HOLD - 1e-4, "{walked:?}");
        }
    }

    /// With motion reduced, the bars go straight to where the game is, and
    /// what waited is forgotten.
    #[test]
    fn reduced_motion_goes_straight_to_the_step() {
        let mut pace = PhasePace::default();
        pace.follow(0.0, at(RailRow::Upkeep), false, false);
        pace.follow(0.1, at(RailRow::Draw), false, false);
        assert!(pace.follow(0.2, at(RailRow::Main1), false, true));
        assert_eq!(pace.shown(), Some(at(RailRow::Main1)));
        assert!(!pace.behind());
    }

    /// Asked something, the steps waiting run by quickly instead of being
    /// skipped: each one is shown, and the step asked about is reached
    /// well within one ordinary hold per step.
    #[test]
    fn an_answer_runs_the_light_quickly_to_the_step() {
        let mut pace = PhasePace::default();
        pace.follow(0.0, at(RailRow::Upkeep), false, false);
        pace.follow(0.01, at(RailRow::Draw), false, false);
        pace.follow(0.01, at(RailRow::Main1), false, false);
        let mut walked = Vec::new();
        let mut now = 0.01;
        while pace.behind() {
            now += 0.01;
            if pace.follow(now, at(RailRow::Main1), true, false) {
                walked.push(pace.shown().unwrap().row());
            }
        }
        assert_eq!(walked, [RailRow::Draw, RailRow::Main1], "no step skipped");
        assert!(now < 2.0 * STEP_HOLD, "caught up only at {now} s");
        assert!(now >= 2.0 * CATCH_UP - 0.02, "it jumped: {now} s");
    }

    /// A long run of passes is shown as its last few steps.
    #[test]
    fn it_never_falls_more_than_a_few_steps_behind() {
        let mut pace = PhasePace::default();
        pace.follow(0.0, at(RailRow::Untap), false, false);
        let rows = [
            RailRow::Upkeep,
            RailRow::Draw,
            RailRow::Main1,
            RailRow::CombatBegin,
            RailRow::Attackers,
            RailRow::CombatEnd,
            RailRow::Main2,
        ];
        for row in rows {
            pace.follow(0.01, at(row), false, false);
        }
        let mut now = 0.01;
        let mut walked = Vec::new();
        while pace.behind() {
            now += STEP_HOLD;
            if pace.follow(now, at(RailRow::Main2), false, false) {
                walked.push(pace.shown().unwrap().row());
            }
        }
        assert_eq!(walked.len(), MAX_BEHIND);
        assert_eq!(walked.last(), Some(&RailRow::Main2));
    }

    fn seat(n: u8) -> PlayerId {
        PlayerId::new(n)
    }

    /// Every seat passes, one frame apart: the wait goes to the house and
    /// back at every step, and to this seat for the frame its standing
    /// orders take. None of it is shown; the table goes on showing the seat
    /// it showed.
    #[test]
    fn a_wait_shorter_than_the_settle_is_never_shown() {
        let mut pace = WaitPace::default();
        assert!(
            pace.follow(0.0, 3, Some(seat(1)), false),
            "the first is shown"
        );
        let frame = 1.0 / 60.0;
        let mut now = 0.0;
        for i in 0..600 {
            now += frame;
            // Three frames on the house, one on this seat, and so on.
            let seen = if i % 4 == 3 {
                Some(seat(0))
            } else {
                Some(seat(1))
            };
            assert!(
                !pace.follow(now, 3, seen, false),
                "shown {:?} at {now} s",
                pace.shown()
            );
        }
        assert_eq!(pace.shown(), WaitShown::On(Some(seat(1))));
    }

    /// A wait that lasts is shown, and no earlier than the settle.
    #[test]
    fn a_wait_that_stands_is_shown_after_the_settle() {
        let mut pace = WaitPace::default();
        pace.follow(0.0, 3, Some(seat(0)), false);
        let mut now = 1.0;
        let mut at = None;
        while at.is_none() && now < 2.0 {
            if pace.follow(now, 3, Some(seat(1)), false) {
                at = Some(now);
            }
            now += 0.01;
        }
        let at = at.expect("the house's wait is shown");
        assert!(
            (1.0 + WAIT_SETTLE..1.0 + WAIT_SETTLE + 0.02).contains(&at),
            "shown at {at} s"
        );
        assert!(!pace.settling());
        // And waiting on nobody is a wait like any other.
        assert!(!pace.follow(3.0, 3, None, false));
        assert!(pace.follow(3.0 + WAIT_SETTLE, 3, None, false));
        assert_eq!(pace.shown(), WaitShown::On(None));
    }

    /// This seat's own unanswered question is shown on the frame it is
    /// asked, and a seat that came back before its rival settled cancels it.
    #[test]
    fn this_seats_own_question_is_shown_at_once() {
        let mut pace = WaitPace::default();
        pace.follow(0.0, 3, Some(seat(1)), false);
        assert!(pace.follow(1.0, 3, Some(seat(0)), true));
        assert_eq!(pace.shown(), WaitShown::On(Some(seat(0))));
        pace.follow(2.0, 3, Some(seat(1)), false);
        assert!(pace.settling());
        assert!(
            !pace.follow(2.1, 3, Some(seat(0)), false),
            "back where it was"
        );
        assert!(!pace.settling(), "the rival is forgotten");
        assert!(!pace.follow(2.2 + WAIT_SETTLE, 3, Some(seat(0)), false));
        assert_eq!(pace.shown(), WaitShown::On(Some(seat(0))));
    }

    /// A turn going backwards, a replay rewound or a new game, starts over:
    /// the first wait is shown at once.
    #[test]
    fn a_turn_going_backwards_starts_over() {
        let mut pace = WaitPace::default();
        pace.follow(0.0, 7, Some(seat(1)), false);
        assert!(pace.follow(0.1, 2, Some(seat(0)), false));
        assert_eq!(pace.shown(), WaitShown::On(Some(seat(0))));
    }
}
