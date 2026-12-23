//! What passes through a game, counted where it passes.
//!
//! Atomics only, bumped with frames that are already in hand: nothing is
//! decoded for it and no lock is taken. The sampler reads the counters every
//! [`super::INTERVAL`] and makes rates of them.
//!
//! The answer time is how long a game takes to say something new to a seat
//! that acted: from the moment the gateway hands the action to the engine to
//! the moment the engine's next state, question or receipt for that seat
//! comes back. It holds the engine's work and the way to its machine, not
//! the player's own network.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// How many chairs are timed. A bigger table's others are not.
const TIMED: usize = 8;

/// One game's counters, since it was made.
pub struct Traffic {
    /// What the times below count from.
    born: Instant,
    /// Frames passed on, in every direction.
    frames: AtomicU64,
    /// Their bytes.
    bytes: AtomicU64,
    /// Per chair, when it acted (nanoseconds since `born`); 0 while nothing
    /// is open.
    asked: [AtomicU64; TIMED],
    /// How many answers were timed.
    answers: AtomicU64,
    /// How long they took together, in nanoseconds.
    waited: AtomicU64,
}

impl Default for Traffic {
    fn default() -> Self {
        Self {
            born: Instant::now(),
            frames: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            asked: [const { AtomicU64::new(0) }; TIMED],
            answers: AtomicU64::new(0),
            waited: AtomicU64::new(0),
        }
    }
}

/// The counters at one instant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub frames: u64,
    pub bytes: u64,
    pub answers: u64,
    pub waited: u64,
}

impl Traffic {
    /// A frame of `bytes` was passed on.
    fn passed(&self, bytes: usize) {
        self.frames.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    /// Seat `seat` sent `frame` to its engine.
    pub fn seat_sent(&self, seat: usize, frame: &[u8]) {
        self.passed(frame.len());
        if acts(frame)
            && let Some(asked) = self.asked.get(seat)
        {
            // The first of two actions in flight keeps its time: what is
            // measured is how long the seat waited.
            let _ =
                asked.compare_exchange(0, self.now().max(1), Ordering::Relaxed, Ordering::Relaxed);
        }
    }

    /// The engine sent `frame` to seat `seat`.
    pub fn seat_told(&self, seat: usize, frame: &[u8]) {
        self.passed(frame.len());
        let Some(asked) = self.asked.get(seat) else {
            return;
        };
        if asked.load(Ordering::Relaxed) == 0 || !answers(frame) {
            return;
        }
        let since = asked.swap(0, Ordering::Relaxed);
        self.answers.fetch_add(1, Ordering::Relaxed);
        self.waited
            .fetch_add(self.now().saturating_sub(since), Ordering::Relaxed);
    }

    /// The engine sent `frame` to everybody who watches.
    pub fn watchers_told(&self, frame: &[u8]) {
        self.passed(frame.len());
    }

    /// The counters now.
    pub fn totals(&self) -> Totals {
        Totals {
            frames: self.frames.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            answers: self.answers.load(Ordering::Relaxed),
            waited: self.waited.load(Ordering::Relaxed),
        }
    }

    fn now(&self) -> u64 {
        u64::try_from(self.born.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

/// The number of the first field of an encoded `Envelope`, which is its
/// case: the oneof is all an envelope holds.
fn case(frame: &[u8]) -> u32 {
    let (Some(&low), high) = (frame.first(), frame.get(1)) else {
        return 0;
    };
    // A tag is a varint of `number << 3 | wire type`; two bytes reach far
    // past the numbers in use.
    let tag = if low & 0x80 == 0 {
        u32::from(low)
    } else {
        u32::from(low & 0x7f) | (u32::from(high.copied().unwrap_or(0) & 0x7f) << 7)
    };
    tag >> 3
}

/// `player_action` and `guarded_action`: a seat's move.
fn acts(frame: &[u8]) -> bool {
    matches!(case(frame), 11 | 51)
}

/// `state_delta`, `choice_request` and `action_receipt`: what a move is
/// answered with.
fn answers(frame: &[u8]) -> bool {
    ANSWERS.contains(&case(frame))
}

/// The numbers [`answers`] looks for; `the_cases_are_the_protocols` holds
/// them to the protocol.
const ANSWERS: [u32; 3] = [10, 12, 52];

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_protocol::v1::{self, Envelope, envelope::Msg};
    use prost::Message as _;

    fn frame(msg: Msg) -> Vec<u8> {
        Envelope { msg: Some(msg) }.encode_to_vec()
    }

    #[test]
    fn the_cases_are_the_protocols() {
        for acting in [
            Msg::PlayerAction(v1::PlayerActionMsg::default()),
            Msg::GuardedAction(v1::GuardedAction::default()),
        ] {
            assert!(acts(&frame(acting)));
        }
        for answering in [
            Msg::ChoiceRequest(v1::ChoiceRequest::default()),
            Msg::StateDelta(v1::StateDelta::default()),
            Msg::ActionReceipt(v1::ActionReceipt::default()),
        ] {
            assert!(answers(&frame(answering)));
        }
        for neither in [
            Msg::GameStatic(v1::GameStaticMsg::default()),
            Msg::Spectators(v1::Spectators { count: 1 }),
            Msg::Heartbeat(v1::Heartbeat::default()),
        ] {
            let bytes = frame(neither);
            assert!(!acts(&bytes) && !answers(&bytes));
        }
        assert!(!acts(&[]) && !answers(&[]) && !acts(&[0xff]));
    }

    #[test]
    fn an_answer_is_timed_from_the_first_action_it_answers() {
        let act = frame(Msg::PlayerAction(v1::PlayerActionMsg::default()));
        let view = frame(Msg::StateDelta(v1::StateDelta::default()));
        let told = frame(Msg::Spectators(v1::Spectators { count: 1 }));
        let traffic = Traffic::default();
        // Nobody asked: a view is a frame and no answer.
        traffic.seat_told(0, &view);
        assert_eq!(traffic.totals().answers, 0);
        traffic.seat_sent(0, &act);
        std::thread::sleep(std::time::Duration::from_millis(2));
        traffic.seat_sent(0, &act);
        traffic.seat_told(0, &told);
        // Another seat's view answers nothing this one asked.
        traffic.seat_told(1, &view);
        assert_eq!(traffic.totals().answers, 0);
        traffic.seat_told(0, &view);
        traffic.seat_told(0, &view);
        let totals = traffic.totals();
        assert_eq!(totals.answers, 1);
        assert!(totals.waited >= 2_000_000, "{totals:?}");
        assert_eq!(totals.frames, 7);
        assert_eq!(
            totals.bytes,
            (2 * act.len() + 4 * view.len() + told.len()) as u64
        );
        // A chair past those timed is counted and not timed.
        traffic.seat_sent(TIMED, &act);
        traffic.seat_told(TIMED, &view);
        assert_eq!(traffic.totals().answers, 1);
    }
}
