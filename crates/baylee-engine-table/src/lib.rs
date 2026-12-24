//! One table of a LAN party: the party program's child, by `baylee-party-wire`'s
//! `table` messages over stdin and stdout.
//!
//! It reads decks while people gather, deals once, plays with the same
//! `EngineRunner` that plays at a gateway, and ends with its owner. It is the
//! only program of a party that knows a card or a rule. Every deck and every
//! frame it gets was written by somebody at the party, so it measures and reads
//! both as a server would: what a guest sends can lose that guest an answer,
//! never the table.
//!
//! The rules read no clock, so the loop here does (`play`).
#![forbid(unsafe_code)]

mod decks;
mod inbox;
mod play;

use baylee_gamehost::HostForesight;
use baylee_party_wire::Broken;
use baylee_party_wire::room::Refusal;
use baylee_party_wire::table::{Engine, FromTable, Message, ToTable};
use inbox::Inbox;
use std::io::{Read, Write};

/// The one argument that starts this mode instead of solo play. It says nothing
/// about the party: that comes over the pipe.
pub const ARGUMENT: &str = "table";

/// Why a table ended before its game did.
#[derive(Debug, thiserror::Error)]
pub enum Stopped {
    /// The owner closed the pipe.
    #[error("the party is over")]
    Gone,
    /// The party program expects another engine.
    #[error("the party program is of another build")]
    OtherEngine,
    /// A message that does not belong here. The pipe is private, so this is a
    /// broken program and nothing a guest can cause.
    #[error("the party program said something out of turn")]
    OutOfTurn,
    /// The pipe failed, or a message is past its limit.
    #[error("the party's pipe failed")]
    Pipe,
}

impl From<Broken> for Stopped {
    fn from(_: Broken) -> Self {
        Self::Pipe
    }
}

/// What is written back.
struct Outbox<W>(W);

impl<W: Write> Outbox<W> {
    fn send(&mut self, message: &Message<FromTable>) -> Result<(), Stopped> {
        baylee_worker::frame::write(
            &mut self.0,
            &message.write()?,
            baylee_party_wire::table::MESSAGE_BYTES,
        )
        .map_err(|_| Stopped::Pipe)
    }

    fn say(&mut self, said: FromTable) -> Result<(), Stopped> {
        self.send(&Message::Said(said))
    }

    /// Does one piece of work the owner holds the time of. What came of it is
    /// sent afterwards: an owner slow to read is not the rules being slow.
    fn work<T>(&mut self, operation: impl FnOnce() -> T) -> Result<T, Stopped> {
        self.send(&Message::Work(baylee_worker::BUSY))?;
        let done = operation();
        self.send(&Message::Work(baylee_worker::IDLE))?;
        Ok(done)
    }
}

/// The engine this program is.
#[must_use]
pub fn engine() -> Engine {
    Engine::new(baylee_view::VIEW_VERSION, baylee_build::engine())
}

/// Runs one table until its game is over or its owner is gone.
///
/// `search` is what the house may spend on looking ahead at this computer.
/// `gone` is called from the reading thread when the owner closed the pipe or
/// broke it, whatever the rules are doing then: the program passes its own exit.
///
/// # Errors
/// [`Stopped`] when it ended before a game did.
pub fn run(
    input: impl Read + Send + 'static,
    output: impl Write,
    search: HostForesight,
    gone: impl FnOnce() + Send + 'static,
) -> Result<(), Stopped> {
    let mut out = Outbox(output);
    let inbox = Inbox::listen(input, gone)?;
    let Message::Said(ToTable::Hello(expected)) = inbox.next()? else {
        return Err(Stopped::OutOfTurn);
    };
    let ours = engine();
    let same = expected == ours;
    out.say(FromTable::Hello(ours))?;
    if !same {
        return Err(Stopped::OtherEngine);
    }
    out.send(&Message::Work(baylee_worker::IDLE))?;
    let mut decks = decks::Decks::default();
    let setup = loop {
        let Message::Said(said) = inbox.next()? else {
            return Err(Stopped::OutOfTurn);
        };
        match said {
            ToTable::Read { deck, sent } => {
                let read = out.work(|| decks.read(deck, *sent))?;
                out.say(read)?;
            }
            ToTable::Forget { deck } => decks.forget(deck),
            ToTable::Judge {
                round,
                chairs,
                setup,
                lead,
            } => {
                let warnings = out.work(|| decks.judge(&chairs, &setup, lead))?;
                out.say(FromTable::Judged { round, warnings })?;
            }
            ToTable::Start(start) => {
                let seed = fresh_seed()?;
                let setup = out.work(|| {
                    play::setup(&start, &decks.deal(&start, seed)?).ok_or(Refusal::Engine)
                })?;
                match setup {
                    Ok(setup) => break setup,
                    Err(why) => out.say(FromTable::NotDealt { why })?,
                }
            }
            ToTable::Hello(_) | ToTable::Attached { .. } | ToTable::Detached { .. } => {
                return Err(Stopped::OutOfTurn);
            }
        }
    };
    drop(decks);
    play::play(setup, search, &inbox, &mut out)
}

/// The game's seed. Nobody at the table may guess it, the host's own client
/// included, so it comes from the system and is told to nobody.
fn fresh_seed() -> Result<u64, Stopped> {
    getrandom::u64().map_err(|_| Stopped::Pipe)
}
