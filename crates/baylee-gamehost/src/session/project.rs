//! A replay: a game record played again on a fresh session, handing on what
//! one perspective is sent at every moment (`docs/protocol/replays.md`
//! §"Replays").
//!
//! Re-exported as `baylee_gamehost::replay`. The record is omniscient; what
//! leaves here is a projection: the frames a socket at one seat (or a
//! spectator) was sent, built by the very functions a live seat's frames come
//! from ([`Session::seat_view`], [`Session::spectator_envelopes`]), after each
//! input applied through the live answer path (`Session::replayed`).
//!
//! **No AI runs**: the house's answers are the record's inputs, and nothing
//! here pumps, so a projection is deterministic.
//!
//! **Checked as it goes**: after every input the engine's hash against the
//! record's ([`Check::Exact`], the same build), else the public table's
//! digest against the record's `seen` ([`Check::Seen`], another build), else
//! the replay is no longer known to be the recorded game: a divergence, which
//! stops it ([`Verify::Stop`]) or is noted and passed ([`Verify::Note`]), the
//! rest [`Check::Unverified`].

use std::ops::ControlFlow;

use super::{SeatKind, Session, choice_envelope};
use crate::record::{self, Line, RECORD_VERSION, hex};
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_engine::choice::Pending;
use baylee_protocol::v1::Envelope;
use baylee_view::{PlayerView, SpectatorView};

pub use crate::record::ReplayError;
pub use baylee_protocol::tape::{Basis, Check, Divergence};

/// Whose view of the game a projection hands on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Perspective {
    /// One seat, exactly as a socket at it would have been told the game.
    Seat(PlayerId),
    /// Nobody in particular: the spectators' stream.
    Public,
    /// One seat with every other hand beside its own. Only for a record its
    /// holder already holds whole (a game this computer hosted against the
    /// house): the caller decides; this crate cannot know where a record
    /// came from.
    AllHands(PlayerId),
    /// One seat, showing only the hidden cards the caller may show: the
    /// seat's own where `own` (else the public table drawn from that seat:
    /// no hand, nothing looked at, the spectators' log and print table), and
    /// beside it the hands of `hands` (`docs/protocol/replays.md`
    /// §"Replays": the seats that consented, are AI, or are the asker's).
    /// `Seat(p)` is
    /// `Shown { seat: p, own: true, hands: ∅, others: every other seat }`;
    /// the caller decides who consented, this crate shows nothing more than
    /// it is told.
    Shown {
        /// The seat the table is drawn from.
        seat: PlayerId,
        /// Whether that seat's own hidden cards are shown.
        own: bool,
        /// The other seats whose hands are shown beside it.
        hands: SeatSet,
        /// With `own`: the other seats whose hidden cards the drawn seat's
        /// own view may still show where it was shown them in the game (a
        /// card of theirs it looked at, `looking_at`; a hand it saw while
        /// controlling them, `controlled_hands`). Every other seat's such
        /// entries are taken out.
        others: SeatSet,
    },
}

/// What a projection tells, normalised from a [`Perspective`].
#[derive(Clone, Copy, Debug)]
enum Lens {
    /// The spectators' stream.
    Public,
    /// A seat, with or without its own hidden cards, and other hands.
    Seat {
        seat: PlayerId,
        own: bool,
        hands: SeatSet,
        others: SeatSet,
    },
}

impl Lens {
    fn of(perspective: Perspective, seats: usize) -> Self {
        let all = |seat: PlayerId| {
            let mut set = SeatSet::new();
            for other in (0..seats)
                .filter_map(|i| u8::try_from(i).ok())
                .map(PlayerId::new)
            {
                if other != seat {
                    set.insert(other);
                }
            }
            set
        };
        match perspective {
            Perspective::Public => Self::Public,
            Perspective::Seat(seat) => Self::Seat {
                seat,
                own: true,
                hands: SeatSet::new(),
                others: all(seat),
            },
            Perspective::AllHands(seat) => Self::Seat {
                seat,
                own: true,
                hands: all(seat),
                others: all(seat),
            },
            Perspective::Shown {
                seat,
                own,
                hands,
                others,
            } => Self::Seat {
                seat,
                own,
                hands,
                others,
            },
        }
    }
}

/// What a check that fails does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Verify {
    /// Stop there; everything before it stands.
    #[default]
    Stop,
    /// Go on, noting where: the player asked to play on.
    Note,
}

/// The frames the perspective is sent after one record input.
#[derive(Debug)]
pub struct Moment {
    /// The record input (its line number `n`) after which they were made;
    /// `None` before the first.
    pub input: Option<u64>,
    /// The record's host time at that input, milliseconds since the Unix
    /// epoch; the first input's before any.
    pub at: u64,
    /// How far this moment is known to be the recorded game's.
    pub check: Check,
    /// The frames, in the order a socket is sent them. Empty when nothing
    /// visible changed: the view (its `seq` aside) is the last one sent and
    /// the log has no new line.
    pub frames: Vec<Envelope>,
}

/// Why a projection ended where it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The record's end, which the replayed game reached too.
    End,
    /// The record ends without an end: its engine died, or it was cut.
    Cut,
    /// A check failed under [`Verify::Stop`] after this input (`None`:
    /// before the first); nothing from it on was handed on.
    Diverged {
        /// The input.
        input: Option<u64>,
    },
    /// This build's engine refused this input.
    Refused {
        /// The input.
        input: u64,
    },
    /// The sink asked to stop.
    Cancelled,
}

/// How far a projection went, and how far it is known to be the record's.
#[derive(Debug, PartialEq, Eq)]
pub struct Projection {
    /// The record inputs applied.
    pub inputs: u64,
    /// The last input whose engine hash was the record's (`None`: none).
    pub exact_to: Option<u64>,
    /// The last input whose `seen` was the record's (`None`: none).
    pub seen_to: Option<u64>,
    /// The first divergence, when one was found.
    pub diverged: Option<Divergence>,
    /// Why it ended.
    pub stop: Stop,
}

/// What the record says the table was after one input, and how the replay
/// compares.
struct Checker {
    verify: Verify,
    exact_to: Option<u64>,
    seen_to: Option<u64>,
    diverged: Option<Divergence>,
}

impl Checker {
    /// Checks the session against what the record holds after `input`. `Err`
    /// is a divergence the caller must stop at.
    fn check<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry>(
        &mut self,
        session: &Session<D, R>,
        input: Option<u64>,
        hash: &str,
        seen: Option<&str>,
    ) -> Result<Check, ()> {
        if self.diverged.is_some() {
            return Ok(Check::Unverified);
        }
        if hex(session.engine.snapshot_hash()) == hash {
            if input.is_some() {
                self.exact_to = input;
                if seen.is_some() {
                    self.seen_to = input;
                }
            }
            return Ok(Check::Exact);
        }
        let replayed = hex(record::seen(session.engine.state()));
        if seen == Some(replayed.as_str()) {
            if input.is_some() {
                self.seen_to = input;
            }
            return Ok(Check::Seen);
        }
        self.diverged = Some(Divergence {
            input,
            by: if seen.is_some() {
                Basis::Seen
            } else {
                Basis::Hash
            },
        });
        match self.verify {
            Verify::Stop => Err(()),
            Verify::Note => Ok(Check::Unverified),
        }
    }

    const fn finish(&self, inputs: u64, stop: Stop) -> Projection {
        Projection {
            inputs,
            exact_to: self.exact_to,
            seen_to: self.seen_to,
            diverged: self.diverged,
            stop,
        }
    }
}

/// The last view handed on, to tell a moment that changed nothing.
enum Last {
    Nothing,
    Seat(Box<PlayerView>),
    Public(Box<SpectatorView>),
}

/// The session and the perspective it is told from.
struct Teller<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry> {
    session: Session<D, R>,
    lens: Lens,
    last: Last,
}

impl<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry> Teller<D, R> {
    /// The frames the perspective is sent now, or none when nothing it can
    /// see changed since the last.
    fn frames(&mut self) -> Vec<Envelope> {
        let session = &mut self.session;
        let over = matches!(session.engine.pending(), Pending::GameOver(_));
        match self.lens {
            Lens::Seat {
                seat,
                own,
                hands,
                others,
            } => {
                let mut view = if own {
                    let mut view = session.seat_view(seat);
                    // A replay's permission is for cards and hands. A viewer
                    // can choose another perspective without owning that role.
                    view.my_role = None;
                    // What the seat was shown of a seat whose hidden cards
                    // this replay may not show.
                    let may = |owner: PlayerId| owner == seat || others.contains(owner);
                    view.looking_at.retain(|object| may(object.owner));
                    view.controlled_hands.retain(|hand| may(hand.player));
                    view
                } else {
                    session.spectator_view().into_player_view(seat)
                };
                session.show_hands_of(&mut view, seat, hands);
                let untold = if own {
                    session.log_untold(seat)
                } else {
                    session.gallery.told < session.log.len()
                };
                let same = match &self.last {
                    Last::Seat(last) => !over && !untold && same_seat_view(last, &view),
                    _ => false,
                };
                if same {
                    return Vec::new();
                }
                let mut out = if own {
                    session.seat_envelopes(seat, &view)
                } else {
                    session.public_envelopes_for(seat, &view)
                };
                if over {
                    out.push(choice_envelope(session.seq, session.engine.pending()));
                }
                self.last = Last::Seat(Box::new(view));
                out
            }
            Lens::Public => {
                let view = session.spectator_view();
                let same = match &self.last {
                    Last::Public(last) => {
                        !over
                            && session.gallery.told >= session.log.len()
                            && same_public_view(last, &view)
                    }
                    _ => false,
                };
                if same {
                    return Vec::new();
                }
                let out = session.spectator_envelopes();
                self.last = Last::Public(Box::new(view));
                out
            }
        }
    }

    /// What the perspective is sent before any input: the opening payload,
    /// the view and the log.
    fn opening(&mut self) -> Vec<Envelope> {
        // A tape's moments stand alone: a reader jumps between them.
        self.session.tell_views_whole();
        match self.lens {
            Lens::Seat { seat, own, .. } => {
                let mut out = vec![if own {
                    self.session.game_static_envelope(seat)
                } else {
                    self.session.public_game_static(seat)
                }];
                out.extend(self.frames());
                out
            }
            Lens::Public => {
                let out = self.session.spectator_snapshot();
                self.last = Last::Public(Box::new(self.session.spectator_view()));
                out
            }
        }
    }
}

fn same_seat_view(last: &PlayerView, now: &PlayerView) -> bool {
    last.seq == now.seq || {
        let mut now = now.clone();
        now.seq = last.seq;
        *last == now
    }
}

fn same_public_view(last: &SpectatorView, now: &SpectatorView) -> bool {
    last.seq == now.seq || {
        let mut now = now.clone();
        now.seq = last.seq;
        *last == now
    }
}

/// Plays `record` again on a fresh session and hands `sink` what
/// `perspective` is sent at every moment: one before the first input, then
/// one after each input (frames empty where nothing visible changed). `names`
/// name the seats in the opening payload (the record names nobody).
///
/// A record cut off mid-line is played up to the cut ([`Stop::Cut`]).
///
/// # Errors
/// The record does not open with a header this build reads, its preset
/// builds no engine, a complete line does not parse, the perspective names a
/// seat the table does not have ([`ReplayError::NoSuchSeat`]), or the record
/// says the game ended where the replayed one has not. A divergence, a
/// refused input and a cancel are not errors: they are how the projection
/// stopped.
pub fn project(
    record: &[u8],
    names: Vec<String>,
    perspective: Perspective,
    verify: Verify,
    sink: impl FnMut(Moment) -> ControlFlow<()>,
) -> Result<Projection, ReplayError> {
    use baylee_core::preset::LoopPolicy;
    use baylee_engine::engine::{DetectLoops, NoLoopDetection};
    match record::loop_policy(record)? {
        LoopPolicy::Off => {
            project_with_detection::<NoLoopDetection>(record, names, perspective, verify, sink)
        }
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            project_with_detection::<DetectLoops>(record, names, perspective, verify, sink)
        }
    }
}

/// Projects a record with the artifact's statically selected loop capability.
/// Preset mismatches are refused before any private view is emitted.
///
/// # Errors
/// As [`project`], including a preset incompatible with `D`.
pub fn project_with_detection<D: baylee_engine::engine::LoopDetection>(
    record: &[u8],
    names: Vec<String>,
    perspective: Perspective,
    verify: Verify,
    sink: impl FnMut(Moment) -> ControlFlow<()>,
) -> Result<Projection, ReplayError> {
    project_with_registry::<D, crate::session::RegistryLookup>(
        record,
        names,
        perspective,
        verify,
        sink,
    )
}

/// Projects through the same statically bound registry/pack as live execution.
/// No record-selected executor or pack substitution is permitted.
///
/// # Errors
/// As [`project_with_detection`], plus refusal of an unsupported native manifest.
pub fn project_with_registry<
    D: baylee_engine::engine::LoopDetection,
    R: crate::session::SessionRegistry,
>(
    record: &[u8],
    names: Vec<String>,
    perspective: Perspective,
    verify: Verify,
    mut sink: impl FnMut(Moment) -> ControlFlow<()>,
) -> Result<Projection, ReplayError> {
    let mut steps = steps::<D, R>(record, names, perspective, verify)?;
    loop {
        match steps.go_on()? {
            Told::Moment(moment) => {
                if sink(moment).is_break() {
                    return Ok(steps.cancelled());
                }
            }
            Told::Done(projection) => return Ok(projection),
        }
    }
}

/// What a projection comes to with its next step.
#[derive(Debug)]
pub enum Told {
    /// The next moment.
    Moment(Moment),
    /// It is over: nothing follows.
    Done(Projection),
}

/// The lines of a record, each read when its turn comes.
type Lines<'r> = Box<dyn Iterator<Item = Result<Line, ReplayError>> + Send + 'r>;

/// A projection one moment at a time, for whoever has other work between two
/// of them: a page has one thread. [`project_with_registry`] is this, driven
/// to its end.
pub struct Steps<'r, D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry> {
    lines: std::iter::Peekable<Lines<'r>>,
    teller: Teller<D, R>,
    checker: Checker,
    /// The record inputs applied.
    inputs: u64,
    /// The moment before the first input, until it is told: its time, and
    /// how the session compared.
    opening: Option<(u64, Result<Check, ()>)>,
}

/// Begins a projection of `record`, as [`project_with_registry`], of which
/// the caller asks for each moment ([`Steps::go_on`]).
///
/// # Errors
/// The record does not open with a header this build reads, its preset
/// builds no engine, or the perspective names a seat the table does not have.
pub fn steps<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry>(
    record: &[u8],
    names: Vec<String>,
    perspective: Perspective,
    verify: Verify,
) -> Result<Steps<'_, D, R>, ReplayError> {
    let lines: Lines<'_> = Box::new(record::lines_of(record));
    let mut lines = lines.peekable();
    let Some(Line::Header {
        record: RECORD_VERSION,
        preset,
        hash,
        seen,
        ..
    }) = lines.next().transpose()?
    else {
        return Err(ReplayError::NoHeader);
    };
    let mut session = Session::<D, R>::with_detection(&preset).ok_or(ReplayError::Unbuildable)?;
    session.describe("replay".into(), names);
    let lens = Lens::of(perspective, session.seats.len());
    if let Lens::Seat { seat, own, .. } = lens {
        match session.seats.get(seat.get() as usize) {
            None => return Err(ReplayError::NoSuchSeat { seat: seat.get() }),
            // An AI chair is told nothing over a socket; taken over it is
            // told what a socket at it would be, and nothing pumps, so the
            // house plays only what the record says it played.
            Some(SeatKind::Ai(_)) if own => {
                session.take_over(seat);
            }
            Some(_) => {}
        }
    }
    let mut checker = Checker {
        verify,
        exact_to: None,
        seen_to: None,
        diverged: None,
    };
    let opening = checker.check(&session, None, &hash, seen.as_deref());
    let first_at = match lines.peek() {
        Some(Ok(
            Line::Input { at, .. }
            | Line::Chair { at, .. }
            | Line::Connection { at, .. }
            | Line::Setting { at, .. }
            | Line::DeclaredMind { at, .. },
        )) => *at,
        _ => 0,
    };
    session.tell_time(first_at);
    Ok(Steps {
        lines,
        teller: Teller {
            session,
            lens,
            last: Last::Nothing,
        },
        checker,
        inputs: 0,
        opening: Some((first_at, opening)),
    })
}

impl<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry> Steps<'_, D, R> {
    /// The next moment, or how it ended. Not asked again after its end.
    ///
    /// # Errors
    /// A complete line that does not parse, or a record that says the game
    /// ended where the replayed one has not.
    pub fn go_on(&mut self) -> Result<Told, ReplayError> {
        if let Some((at, opening)) = self.opening.take() {
            let Ok(check) = opening else {
                return Ok(self.done(Stop::Diverged { input: None }));
            };
            return Ok(Told::Moment(Moment {
                input: None,
                at,
                check,
                frames: self.teller.opening(),
            }));
        }
        while let Some(line) = self.lines.next() {
            match line? {
                Line::Header { .. } => return Err(ReplayError::NoHeader),
                Line::Chair { .. }
                | Line::Connection { .. }
                | Line::Setting { .. }
                | Line::DeclaredMind { .. } => {}
                Line::Input {
                    n,
                    at,
                    seat,
                    by,
                    action,
                    hash,
                    seen,
                    ..
                } => {
                    let session = &mut self.teller.session;
                    session.tell_time(at);
                    if !session.replayed(PlayerId::new(seat), by, action) {
                        return Ok(self.done(Stop::Refused { input: n }));
                    }
                    self.inputs += 1;
                    let Ok(check) = self.checker.check(session, Some(n), &hash, seen.as_deref())
                    else {
                        return Ok(self.done(Stop::Diverged { input: Some(n) }));
                    };
                    return Ok(Told::Moment(Moment {
                        input: Some(n),
                        at,
                        check,
                        frames: self.teller.frames(),
                    }));
                }
                Line::End { n, .. } => {
                    let pending = self.teller.session.engine.pending();
                    if !matches!(pending, Pending::GameOver(_)) {
                        return Err(ReplayError::NotOver { n });
                    }
                    return Ok(self.done(Stop::End));
                }
            }
        }
        Ok(self.done(Stop::Cut))
    }

    fn done(&self, stop: Stop) -> Told {
        Told::Done(self.checker.finish(self.inputs, stop))
    }

    /// How far it came, for a caller who asks for no more of it.
    #[must_use]
    pub fn cancelled(&self) -> Projection {
        self.checker.finish(self.inputs, Stop::Cancelled)
    }
}

pub use baylee_record::{Controller, SeatSummary, Summary, deck_colours, summary};

#[cfg(test)]
mod smoke {
    use super::*;
    use baylee_protocol::v1;

    fn kind(env: &Envelope) -> &'static str {
        match env.msg {
            Some(v1::envelope::Msg::GameStatic(_)) => "static",
            Some(v1::envelope::Msg::StateDelta(_)) => "delta",
            Some(v1::envelope::Msg::ChoiceRequest(_)) => "choice",
            _ => "other",
        }
    }

    fn run(perspective: Perspective) -> (Projection, Vec<Moment>, u64) {
        let record = crate::record::tests::played(3).take_record();
        let inputs = crate::record::tests::lines(&record)
            .iter()
            .filter_map(|l| match l {
                Line::Input { n, .. } => Some(*n),
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut moments = Vec::new();
        let projection = project(
            &record,
            vec!["A".into(), "B".into()],
            perspective,
            Verify::Stop,
            |m| {
                moments.push(m);
                ControlFlow::Continue(())
            },
        )
        .expect("projects");
        assert_eq!(projection.inputs, inputs.len() as u64);
        (projection, moments, *inputs.last().unwrap())
    }

    #[test]
    fn a_whole_record_projects_exactly_for_a_seat_and_the_public() {
        for perspective in [
            Perspective::Seat(PlayerId::new(0)),
            Perspective::Seat(PlayerId::new(1)),
            Perspective::Public,
            Perspective::AllHands(PlayerId::new(0)),
        ] {
            let (projection, moments, last) = run(perspective);
            assert_eq!(projection.stop, Stop::End, "{perspective:?}");
            assert_eq!(projection.exact_to, Some(last));
            assert!(moments.iter().all(|m| m.check == Check::Exact));
            let first: Vec<_> = moments[0].frames.iter().map(kind).collect();
            assert_eq!(first[0], "static", "{perspective:?}: {first:?}");
            assert!(first.contains(&"delta"));
            let shown = moments.iter().filter(|m| !m.frames.is_empty()).count();
            assert!(
                shown > 10 && shown < moments.len(),
                "{perspective:?}: {shown}"
            );
            let end: Vec<_> = moments
                .iter()
                .rev()
                .find(|m| !m.frames.is_empty())
                .unwrap()
                .frames
                .iter()
                .map(kind)
                .collect();
            assert_eq!(
                end.iter().filter(|k| **k == "choice").count(),
                1,
                "{perspective:?}: {end:?}"
            );
            assert_eq!(end.last(), Some(&"choice"));
        }
    }
}
