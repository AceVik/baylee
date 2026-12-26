//! What passes through a game, counted where it passes.
//!
//! The counters are atomics, bumped with frames that are already in hand:
//! nothing is decoded for them and no lock is taken. The sampler reads them
//! every [`super::INTERVAL`] and makes rates of them.
//!
//! The answer time is how long a game takes to say something new to a seat
//! that acted: from the moment the gateway hands the action to the engine to
//! the moment the engine's next state, question or receipt for that seat
//! comes back. It holds the engine's work and the way to its machine, not
//! the player's own network.
//!
//! Which seat holds a question, and since when, is read off the same frames
//! for the administrator's list of tables. A question is decoded for its
//! number alone, under a lock of that seat's own.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use baylee_protocol::v1::{Envelope, envelope::Msg};
use parking_lot::Mutex;
use prost::Message as _;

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
    /// Per chair, the question it holds or held last.
    questions: [Mutex<Option<Question>>; TIMED],
}

/// A question the engine asked a seat.
struct Question {
    /// Its number, the same each time it is asked again.
    decision: Option<u64>,
    /// When it was asked first.
    since: Instant,
    /// Whether it still waits for its answer.
    open: bool,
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
            questions: [const { Mutex::new(None) }; TIMED],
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
        self.questioned(seat, frame);
        let Some(asked) = self.asked.get(seat) else {
            return;
        };
        if asked.load(Ordering::Relaxed) == 0 || !answers(frame) {
            return;
        }
        let since = asked.swap(0, Ordering::Relaxed);
        let waited = self.now().saturating_sub(since);
        self.answers.fetch_add(1, Ordering::Relaxed);
        self.waited.fetch_add(waited, Ordering::Relaxed);
        super::answer_times::answered(waited);
    }

    /// The engine sent `frame` to everybody who watches.
    pub fn watchers_told(&self, frame: &[u8]) {
        self.passed(frame.len());
    }

    /// Notes what `frame` says of the question `seat` holds. The engine sends
    /// every seat its new view and then asks again whoever still holds a
    /// question, by the same number: a view alone says that it is answered.
    fn questioned(&self, seat: usize, frame: &[u8]) {
        let Some(question) = self.questions.get(seat) else {
            return;
        };
        match case(frame) {
            VIEW => {
                if let Some(question) = question.lock().as_mut() {
                    question.open = false;
                }
            }
            QUESTION => {
                let decision = decision_of(frame);
                let mut held = question.lock();
                match held.as_mut() {
                    Some(held) if decision.is_some() && held.decision == decision => {
                        held.open = true;
                    }
                    _ => {
                        *held = Some(Question {
                            decision,
                            since: Instant::now(),
                            open: true,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    /// The seats that hold a question now, and for how long.
    pub(crate) fn asked(&self) -> Vec<(usize, Duration)> {
        self.questions
            .iter()
            .enumerate()
            .filter_map(|(seat, question)| {
                let held = question.lock();
                let held = held.as_ref().filter(|held| held.open)?;
                Some((seat, held.since.elapsed()))
            })
            .collect()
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

/// `state_delta`.
const VIEW: u32 = 12;
/// `choice_request`.
const QUESTION: u32 = 10;

/// The number of the question in a `choice_request`; none from an engine that
/// numbers none, whose every asking counts as a new question.
fn decision_of(frame: &[u8]) -> Option<u64> {
    match Envelope::decode(frame).ok()?.msg? {
        Msg::ChoiceRequest(question) => question.decision_id,
        _ => None,
    }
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
    use baylee_protocol::v1;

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

    #[test]
    fn a_question_stands_from_its_first_asking_until_a_view_without_it() {
        let act = frame(Msg::PlayerAction(v1::PlayerActionMsg::default()));
        let view = frame(Msg::StateDelta(v1::StateDelta::default()));
        let ask = |decision_id| {
            frame(Msg::ChoiceRequest(v1::ChoiceRequest {
                decision_id,
                ..v1::ChoiceRequest::default()
            }))
        };
        let traffic = Traffic::default();
        let seats = || -> Vec<usize> { traffic.asked().iter().map(|(seat, _)| *seat).collect() };
        assert!(seats().is_empty());
        traffic.seat_told(1, &view);
        traffic.seat_told(1, &ask(Some(7)));
        std::thread::sleep(Duration::from_millis(5));
        // Another player moved: the same question again, and an answer the
        // engine refuses leaves it open.
        traffic.seat_told(1, &view);
        traffic.seat_told(1, &ask(Some(7)));
        traffic.seat_sent(1, &act);
        assert_eq!(seats(), [1]);
        assert!(traffic.asked()[0].1 >= Duration::from_millis(5));
        traffic.seat_told(1, &view);
        assert!(seats().is_empty());
        std::thread::sleep(Duration::from_millis(5));
        let before = Instant::now();
        traffic.seat_told(1, &ask(Some(8)));
        assert!(traffic.asked()[0].1 <= before.elapsed());
        traffic.seat_told(TIMED, &ask(Some(9)));
        assert_eq!(seats(), [1]);
    }
}
