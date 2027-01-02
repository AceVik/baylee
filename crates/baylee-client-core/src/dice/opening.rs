//! Who begins, kept back until the table has rolled for it.
//!
//! Every view names the active player, from the first one on. Drawn as it
//! comes, the turn hand, the name plate and the step light all say who won a
//! roll whose dice have not been thrown yet. So the name is taken out of the
//! view where the client takes it in, and nothing that reads the view can
//! tell: [`NOBODY`] stands in it until the last die lies and the turn hand
//! has come to rest on whoever begins.
//!
//! It is kept from the eye and from nothing else. The game goes on, the hands
//! are decided, and a client that shows no dice keeps nothing back.

use baylee_core::ids::PlayerId;
use baylee_view::{LogEvent, LogTail, PlayerView};

/// Stands for the active player in a view that may not name them yet. No seat
/// has this number, so no plate, hand or light finds itself meant.
pub const NOBODY: PlayerId = PlayerId::new(u8::MAX);

/// Who begins, while the table does not say so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Kept {
    active: PlayerId,
    partner: Option<PlayerId>,
}

/// What the table says of who begins. By default everything: it is only kept
/// back where it is rolled for ([`Opening::keep`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Opening {
    kept: Option<Kept>,
    falls: bool,
}

impl Opening {
    /// Whether nobody is told yet.
    #[must_use]
    pub const fn keeps(&self) -> bool {
        self.kept.is_some()
    }

    /// Who begins, while nobody is told: for the dice, which have to end so.
    #[must_use]
    pub fn begins(&self) -> Option<PlayerId> {
        self.kept.map(|kept| kept.active)
    }

    /// Takes the active player out of `view`, and holds them. A partner who
    /// shares the turn goes with them.
    pub fn keep(&mut self, view: &mut PlayerView) {
        self.kept = Some(Kept {
            active: std::mem::replace(&mut view.active, NOBODY),
            partner: view.active_partner.take(),
        });
    }

    /// The last die lies: from here on the turn hand may go to who begins.
    pub fn fall(&mut self) {
        self.falls = self.keeps();
    }

    /// Where the turn hand of the player `me` goes, once it may: to their own
    /// seat where a partner leads the turn they share
    /// ([`crate::decision::turn_focus`]).
    #[must_use]
    pub fn falls_on(&self, me: PlayerId) -> Option<PlayerId> {
        let kept = self.kept.filter(|_| self.falls)?;
        Some(if kept.partner == Some(me) {
            me
        } else {
            kept.active
        })
    }

    /// Puts who begins back into `view` and keeps nothing any more. Says who
    /// it is, the first time.
    pub fn tell(&mut self, view: Option<&mut PlayerView>) -> Option<PlayerId> {
        let kept = self.kept.take()?;
        self.falls = false;
        if let Some(view) = view {
            (view.active, view.active_partner) = (kept.active, kept.partner);
        }
        Some(kept.active)
    }
}

/// Whether anybody rolls for the first turn of the game `view` opens. Not
/// where its rules say who takes it (CR 904.6), and not once it has begun.
#[must_use]
pub fn rolled_for(view: &PlayerView) -> bool {
    view.turn <= 1 && view.archenemy().is_none()
}

/// Whether the first turn has come with `next`, which follows `last`: the
/// turn has started, or the last opening hand is decided and the game asks
/// what it asks with the first player in mind (CR 103.6).
#[must_use]
pub fn begun(last: Option<&PlayerView>, next: &PlayerView, log: Option<&LogTail>) -> bool {
    let started =
        |entry: &baylee_view::LogEntry| matches!(entry.event, LogEvent::TurnStarted { .. });
    next.turn > 1
        || log.is_some_and(|tail| tail.entries.iter().any(started))
        || next.deciding.is_empty() && last.is_some_and(|view| !view.deciding.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ViewBuilder;

    fn p(seat: u8) -> PlayerId {
        PlayerId::new(seat)
    }

    fn opened_by(begins: u8, partner: Option<u8>) -> PlayerView {
        let mut view = ViewBuilder::new(4).build();
        (view.turn, view.active) = (1, p(begins));
        view.active_partner = partner.map(p);
        view.deciding = (0..4).map(p).collect();
        view
    }

    #[test]
    fn a_kept_view_is_the_same_whoever_begins() {
        let kept = |begins, partner| {
            let mut view = opened_by(begins, partner);
            let mut opening = Opening::default();
            opening.keep(&mut view);
            assert!(opening.keeps());
            assert_eq!(opening.falls_on(p(0)), None, "not before the dice lie");
            view
        };
        let first = kept(0, None);
        assert!((0..8).all(|seat| !first.is_active(p(seat))));
        for other in [kept(1, None), kept(3, None), kept(2, Some(3))] {
            assert_eq!(other, first);
        }
    }

    #[test]
    fn what_was_kept_comes_back_whole_and_once() {
        let whole = opened_by(2, Some(3));
        let mut view = whole.clone();
        let mut opening = Opening::default();
        opening.keep(&mut view);
        opening.fall();
        assert_eq!(opening.falls_on(p(0)), Some(p(2)));
        assert_eq!(opening.falls_on(p(3)), Some(p(3)), "the partner's own seat");
        assert_eq!(opening.tell(Some(&mut view)), Some(p(2)));
        assert_eq!(view, whole);
        assert!(!opening.keeps());
        assert_eq!(opening.tell(Some(&mut view)), None);
    }

    #[test]
    fn the_first_turn_comes_with_the_last_opening_hand() {
        let deciding = opened_by(1, None);
        let mut decided = deciding.clone();
        decided.deciding = baylee_core::ids::SeatSet::new();
        assert!(!begun(None, &deciding, None));
        assert!(!begun(Some(&deciding), &deciding, None));
        assert!(!begun(None, &decided, None), "nothing was asked yet");
        assert!(begun(Some(&deciding), &decided, None));
        decided.turn = 2;
        assert!(begun(None, &decided, None));
    }
}
