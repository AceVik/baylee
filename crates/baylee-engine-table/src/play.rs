//! The game: frames from the seats, frames to them, and the clocks between.
//!
//! The loop of `baylee-engine-server`'s attachment without a socket: whatever
//! is due first is done first, then a message, then a slice of the house's own
//! moves.

use crate::inbox::{Heard, Inbox};
use crate::{Outbox, Stopped};
use baylee_core::preset::{GamePreset, LoopPolicy};
use baylee_engine::engine::{DetectLoops, LoopDetection, NoLoopDetection};
use baylee_engine_runner::{ATTACHED_PUMP_SLICE, Armed, CURTAIN_SECS, Clock, EngineRunner};
use baylee_gamehost::HostForesight;
use baylee_local_link::wire::Contract;
use baylee_party_wire::table::{FromTable, Message, Player, Start, ToTable};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use std::io::Write;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// A game ready to be dealt.
pub(super) struct Setup {
    order: v1::GameSetup,
    loops: LoopPolicy,
}

/// The runner's order for `preset`, with who sits where.
pub(super) fn setup(start: &Start, preset: &GamePreset) -> Option<Setup> {
    let people: Vec<bool> = start
        .chairs
        .iter()
        .map(|chair| matches!(chair.player, Player::Person(_)))
        .collect();
    let loops = preset.house_rules.loop_policy;
    Some(Setup {
        order: v1::GameSetup {
            game_id: start.game.to_string(),
            preset_json: serde_json::to_vec(preset).ok()?,
            seat_names: start
                .chairs
                .iter()
                .map(|chair| match &chair.player {
                    Player::Person(name) => name.clone(),
                    // As a gateway names it; a client has its own word.
                    Player::House(_) => "House AI".to_owned(),
                })
                .collect(),
            // Nobody at a party has an account anybody could add.
            seat_guests: people.clone(),
            seat_accounts: people,
            execution: Contract::new(loops).execution.to_metadata(),
            resume_record: Vec::new(),
            resume_pieces: 0,
        },
        loops,
    })
}

/// Deals and plays to the end.
pub(super) fn play<W: Write>(
    setup: Setup,
    search: HostForesight,
    inbox: &Inbox,
    out: &mut Outbox<W>,
) -> Result<(), Stopped> {
    match setup.loops {
        LoopPolicy::Off => Table::<NoLoopDetection, W>::new(search, inbox, out).run(setup.order),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            Table::<DetectLoops, W>::new(search, inbox, out).run(setup.order)
        }
    }
}

/// What is due next.
#[derive(Clone, Copy)]
enum Due {
    Record,
    Arrival,
    Curtain,
    Clock(Clock),
}

struct Table<'a, D: LoopDetection, W> {
    runner: EngineRunner<D>,
    inbox: &'a Inbox,
    out: &'a mut Outbox<W>,
    began: Instant,
    armed: Armed<Instant>,
    curtain: Option<Instant>,
}

impl<'a, D: LoopDetection, W: Write> Table<'a, D, W> {
    fn new(search: HostForesight, inbox: &'a Inbox, out: &'a mut Outbox<W>) -> Self {
        Self {
            runner: EngineRunner::default()
                .with_pump_budget(ATTACHED_PUMP_SLICE)
                .with_foresight(Some(search)),
            inbox,
            out,
            began: Instant::now(),
            armed: Armed::default(),
            curtain: None,
        }
    }

    fn run(mut self, order: v1::GameSetup) -> Result<(), Stopped> {
        self.handle(Msg::GameSetup(order))?;
        if !self.runner.ready() {
            return Err(Stopped::Pipe);
        }
        self.out.say(FromTable::Dealt)?;
        while !self.runner.finished() {
            self.turn()?;
        }
        self.out.say(FromTable::Over)?;
        // The owner reads the last frames in its own time and then closes the
        // pipe. What a seat still sends meanwhile has no game to go to.
        while self.inbox.next().is_ok() {}
        Ok(())
    }

    /// Does whatever comes first.
    fn turn(&mut self) -> Result<(), Stopped> {
        self.runner.wait_from(self.elapsed());
        let now = Instant::now();
        let next = self.next(now);
        if let Some((due, at)) = next
            && at <= now
        {
            return self.due(due);
        }
        let heard = if self.runner.needs_pump() {
            self.inbox.ready()?
        } else {
            self.inbox.until(next.map(|(_, at)| at))?
        };
        match heard {
            Heard::Message(message) => self.message(message),
            Heard::Nothing if self.runner.needs_pump() => {
                let remaining = self.remaining();
                self.work(|runner| runner.pump_slice(&remaining))
            }
            Heard::Nothing => Ok(()),
        }
    }

    /// The first thing due, by time; of two that are both due, the record,
    /// then the table's arrival, then the clocks.
    fn next(&mut self, now: Instant) -> Option<(Due, Instant)> {
        self.armed.sync(&self.runner.clocks(), |clock| {
            now + Duration::from_secs(u64::from(clock.secs))
        });
        self.curtain = (self.runner.curtain_pending() && self.runner.entrance_deadline().is_none())
            .then(|| {
                self.curtain
                    .unwrap_or_else(|| now + Duration::from_secs(u64::from(CURTAIN_SECS)))
            });
        let wall = wall_ms();
        let at = |ms: u64| now + Duration::from_millis(ms.saturating_sub(wall));
        let due = [
            (Due::Record, self.runner.record_deadline().map(at)),
            (Due::Arrival, self.runner.entrance_deadline().map(at)),
            (Due::Curtain, self.curtain),
        ];
        let clock = self.armed.next().map(|(clock, at)| (Due::Clock(clock), at));
        let dues = || {
            due.iter()
                .filter_map(|(due, at)| Some((*due, (*at)?)))
                .chain(clock)
        };
        dues()
            .find(|(_, at)| *at <= now)
            .or_else(|| dues().min_by_key(|(_, at)| *at))
    }

    fn due(&mut self, due: Due) -> Result<(), Stopped> {
        if let Due::Clock(clock) = due {
            self.armed.fired(clock);
        }
        self.work(|runner| match due {
            Due::Record => runner.flush_record_due(),
            Due::Arrival => runner.finish_entrance(),
            Due::Curtain => runner.preparation_expired(),
            Due::Clock(clock) => runner.timeout(clock),
        })
    }

    fn message(&mut self, message: Message<ToTable>) -> Result<(), Stopped> {
        match message {
            Message::Frame { seat, frame } => self.handle(Msg::SeatFrame(v1::SeatFrame {
                seat: u32::from(seat),
                envelope: frame.into(),
            })),
            Message::Said(ToTable::Attached { seat }) => {
                self.handle(Msg::SeatAttached(v1::SeatAttached {
                    seat: u32::from(seat),
                    ..v1::SeatAttached::default()
                }))
            }
            Message::Said(ToTable::Detached { seat, left }) => {
                self.handle(Msg::SeatDetached(v1::SeatDetached {
                    seat: u32::from(seat),
                    left,
                }))
            }
            // A deck changed while the table was being dealt.
            Message::Said(ToTable::Forget { .. }) => Ok(()),
            Message::Said(_) | Message::Record(_) | Message::Work(_) => Err(Stopped::OutOfTurn),
        }
    }

    fn handle(&mut self, msg: Msg) -> Result<(), Stopped> {
        let remaining = self.remaining();
        self.work(|runner| runner.handle(Envelope { msg: Some(msg) }, &remaining))
    }

    /// One thing the runner does, told first what time it is.
    fn work(
        &mut self,
        operation: impl FnOnce(&mut EngineRunner<D>) -> Vec<Envelope>,
    ) -> Result<(), Stopped> {
        self.runner.measure_until(self.elapsed());
        self.runner.tell_time(wall_ms());
        let runner = &mut self.runner;
        let envelopes = self.out.work(|| operation(runner))?;
        self.send(envelopes)
    }

    fn send(&mut self, envelopes: Vec<Envelope>) -> Result<(), Stopped> {
        for envelope in envelopes {
            match envelope.msg {
                Some(Msg::SeatFrame(frame)) => {
                    let seat = u8::try_from(frame.seat).map_err(|_| Stopped::Pipe)?;
                    self.out.send(&Message::Frame {
                        seat,
                        frame: frame.envelope.into(),
                    })?;
                }
                Some(Msg::GameRecordChunk(piece)) => {
                    self.out.send(&Message::Record(piece.data))?;
                }
                // The end is the runner's own word (`finished`), and nobody
                // watches yet.
                _ => {}
            }
        }
        Ok(())
    }

    fn remaining(&self) -> Vec<(Clock, u32)> {
        let now = Instant::now();
        self.armed.remaining(|at| {
            u32::try_from(at.saturating_duration_since(now).as_millis()).unwrap_or(u32::MAX)
        })
    }

    fn elapsed(&self) -> u64 {
        u64::try_from(self.began.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

fn wall_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}
