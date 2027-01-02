//! The steps of a call between two people, from the first ring to the end:
//! who rings, who takes it, on which of their devices, and what happens when
//! nobody does.
//!
//! What the two ends tell each other travels sealed and signed between the
//! two accounts, as a private message does. So [`Calls::hear`] is told who
//! sent a letter and need not believe what stands in it. It still believes
//! little: a letter of another call, of a device that has no part in it, or
//! one that comes too late changes nothing.
//!
//! Nothing here opens a line or reads a clock. What is to be done stands in
//! [`Calls::order`].

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The most bytes of a letter, as it is before sealing.
pub const MOST: usize = 4096;
/// How long it rings.
pub const RINGS: Duration = Duration::from_secs(45);
/// How long the two ends may take to hear each other once the call is taken.
const JOINS: Duration = Duration::from_secs(20);
/// How long a line that broke may take to come back.
const MENDS: Duration = Duration::from_secs(30);
/// How long one try to mend it gets before the next.
const TRY: Duration = Duration::from_secs(5);
/// How long a call that is over is remembered, so that nothing that comes
/// late begins it again.
const REMEMBERED: Duration = Duration::from_secs(600);
const MOST_REMEMBERED: usize = 128;
/// How often one person may ring within a minute.
const MOST_RINGS: usize = 4;
/// How often the other side may ask within [`MENDED`] that the line is mended.
const MOST_MENDS: usize = 4;
const MENDED: Duration = Duration::from_secs(20);
/// The most devices one person has.
const MOST_DEVICES: usize = 8;
/// The most addresses in one letter.
pub const MOST_PLACES: usize = 8;
const VERSION: u8 = 1;

/// One device of one person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// The person's tag.
    pub tag: u32,
    /// The device's fingerprint.
    pub id: String,
}

/// Why a call was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum No {
    /// They would rather not.
    Declined,
    /// They are in another one.
    Busy,
}

/// How a call ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// One of the two hung up, or took the ring back.
    HungUp,
    /// The other side would rather not.
    Declined,
    /// The other side is in another one.
    Busy,
    /// Nobody took it.
    Nobody,
    /// It is going on at another device of the same person.
    Elsewhere,
    /// The two ends lost each other.
    Lost,
}

/// What one end tells the other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Say {
    Ring {
        film: bool,
        offer: String,
    },
    /// It rings here.
    Rings,
    Takes {
        answer: String,
    },
    No(No),
    /// The ring is over, because another device took it or nobody did.
    Stop {
        taken: bool,
    },
    Places(Vec<String>),
    /// Nothing comes here any more: make a new offer.
    Deaf,
    /// The line broke; here is a new offer, and its count.
    Mend {
        turn: u8,
        offer: String,
    },
    Mended {
        turn: u8,
        answer: String,
    },
    Ends,
}

#[derive(Serialize, Deserialize)]
struct Letter {
    version: u8,
    call: Uuid,
    say: Say,
}

/// What is to be done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Seal this for these devices, and send it.
    Tell {
        /// All of one person.
        to: Vec<Device>,
        /// At most [`MOST`] bytes.
        letter: Vec<u8>,
    },
    /// Somebody calls. [`Calls::take`] or [`Calls::leave`] answers.
    Ringing {
        /// Their tag.
        tag: u32,
        /// With pictures.
        film: bool,
    },
    /// It rings at the other side.
    Reached,
    /// The own call was taken: give this to the line.
    Settle(String),
    /// Both called each other, and the other one's call stands: answer this
    /// offer at once with [`Calls::take`].
    Meet(String),
    /// Addresses of the other side, for the line.
    Places(Vec<String>),
    /// Make a new offer for the line, for [`Calls::mend`].
    Again,
    /// Answer this offer for the broken line with [`Calls::mended`].
    Mend(String),
    /// Give this to the broken line.
    Mended(String),
    /// It is over.
    Over(End),
    /// Leave a line for them that they missed a call.
    Missed {
        /// Their tag.
        tag: u32,
        /// With pictures.
        film: bool,
    },
}

/// Where a call stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The own one, and nobody has taken it yet.
    Calling,
    /// Somebody else's, not yet taken.
    Ringing,
    /// Taken, and the two ends look for each other.
    Joining,
    /// The two ends hear each other.
    Talking,
    /// They lost each other, and try again.
    Mending,
}

struct Call {
    id: Uuid,
    stage: Stage,
    /// This end began it.
    own: bool,
    film: bool,
    /// The other side's devices; one, once it is taken.
    with: Vec<Device>,
    /// What to answer.
    offer: String,
    /// How often the line was mended.
    turn: u8,
    until: Option<Instant>,
    /// When to try once more to mend the line.
    again: Option<Instant>,
    /// Addresses that came before the line could take them.
    early: Vec<String>,
    /// The own addresses, as long as nobody has taken the call.
    places: Vec<String>,
    /// When the other side asked that the line is mended.
    asked: VecDeque<Instant>,
}

impl Call {
    fn new(id: Uuid, stage: Stage, film: bool, with: Vec<Device>, now: Instant) -> Self {
        Self {
            id,
            stage,
            own: stage == Stage::Calling,
            film,
            with,
            offer: String::new(),
            turn: 0,
            until: Some(now + RINGS),
            again: None,
            early: Vec::new(),
            places: Vec::new(),
            asked: VecDeque::new(),
        }
    }

    /// Whether the other side may ask once more that the line is mended.
    fn may_ask(&mut self, now: Instant) -> bool {
        self.asked.retain(|asked| now < *asked + MENDED);
        let may = self.asked.len() < MOST_MENDS;
        if may {
            self.asked.push_back(now);
        }
        may
    }
}

/// The calls of one account, of which one at a time can go on.
pub struct Calls {
    tag: u32,
    hidden: bool,
    call: Option<Call>,
    over: VecDeque<(Uuid, Instant)>,
    rings: VecDeque<(u32, Instant)>,
    orders: VecDeque<Order>,
}

impl Calls {
    /// For the account with this tag.
    #[must_use]
    pub fn new(tag: u32) -> Self {
        Self {
            tag,
            hidden: false,
            call: None,
            over: VecDeque::new(),
            rings: VecDeque::new(),
            orders: VecDeque::new(),
        }
    }

    /// Whether the account shows itself as away. Nobody who rings then learns
    /// from this device that it is there, until the call is taken.
    pub fn hide(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    /// Where the call stands, if there is one.
    #[must_use]
    pub fn stage(&self) -> Option<Stage> {
        self.call.as_ref().map(|call| call.stage)
    }

    /// Its name.
    #[must_use]
    pub fn id(&self) -> Option<Uuid> {
        Some(self.call.as_ref()?.id)
    }

    /// Who it is with.
    #[must_use]
    pub fn with(&self) -> Option<u32> {
        Some(self.call.as_ref()?.with.first()?.tag)
    }

    /// The offer of the call that rings here.
    #[must_use]
    pub fn offer(&self) -> Option<&str> {
        let call = self.call.as_ref()?;
        (call.stage == Stage::Ringing).then_some(&*call.offer)
    }

    /// What is to be done next.
    pub fn order(&mut self) -> Option<Order> {
        self.orders.pop_front()
    }

    /// Calls a person on all their devices. `false` when that cannot be: a
    /// call goes on already, or there is nobody to call.
    pub fn ring(
        &mut self,
        now: Instant,
        id: Uuid,
        devices: Vec<Device>,
        film: bool,
        offer: String,
    ) -> bool {
        let one = devices.first().map(|device| device.tag);
        if self.call.is_some()
            || one.is_none_or(|tag| tag == self.tag)
            || devices.len() > MOST_DEVICES
            || devices.iter().any(|device| Some(device.tag) != one)
        {
            return false;
        }
        self.call = Some(Call::new(id, Stage::Calling, film, devices, now));
        self.tell(Say::Ring { film, offer });
        true
    }

    /// Takes the call that rings here.
    pub fn take(&mut self, now: Instant, answer: String) -> bool {
        let Some(call) = self.at(&[Stage::Ringing]) else {
            return false;
        };
        call.stage = Stage::Joining;
        call.until = Some(now + JOINS);
        let early = std::mem::take(&mut call.early);
        self.tell(Say::Takes { answer });
        self.places_for_the_line(early);
        true
    }

    /// Ends whatever goes on: declines, takes the own ring back or hangs up.
    pub fn leave(&mut self, now: Instant) {
        let Some(call) = &self.call else { return };
        let (say, missed) = match call.stage {
            Stage::Ringing => (Say::No(No::Declined), false),
            Stage::Calling => (Say::Stop { taken: false }, true),
            _ => (Say::Ends, false),
        };
        if !self.hidden || call.stage != Stage::Ringing {
            self.tell(say);
        }
        self.finish(now, End::HungUp, missed);
    }

    /// The own addresses, for the other side. Neither side hears of the other
    /// one's before the call is taken.
    pub fn here(&mut self, places: &[String]) {
        let Some(call) = &mut self.call else { return };
        match call.stage {
            Stage::Ringing => return,
            Stage::Calling => {
                let free = (3 * MOST_PLACES).saturating_sub(call.places.len());
                call.places.extend(places.iter().take(free).cloned());
                return;
            }
            _ => {}
        }
        for part in places.chunks(MOST_PLACES) {
            self.tell(Say::Places(part.to_vec()));
        }
    }

    /// The two ends hear each other.
    pub fn up(&mut self) {
        if let Some(call) = self.at(&[Stage::Joining, Stage::Mending]) {
            call.stage = Stage::Talking;
            call.until = None;
            call.again = None;
        }
    }

    /// Nothing comes any more, or this end moved to another network.
    pub fn down(&mut self, now: Instant) {
        if let Some(call) = self.at(&[Stage::Talking]) {
            call.stage = Stage::Mending;
            call.until = Some(now + MENDS);
            self.try_again(now);
        }
    }

    /// The one that called makes the offers, so that two never cross.
    fn try_again(&mut self, now: Instant) {
        let Some(call) = &mut self.call else { return };
        call.again = Some(now + TRY);
        if call.own {
            self.orders.push_back(Order::Again);
        } else {
            self.tell(Say::Deaf);
        }
    }

    /// The offer for a line that broke.
    pub fn mend(&mut self, offer: String) {
        let Some(call) = self.at(&[Stage::Mending, Stage::Talking]) else {
            return;
        };
        call.turn = call.turn.wrapping_add(1);
        let turn = call.turn;
        self.tell(Say::Mend { turn, offer });
    }

    /// The answer to [`Order::Mend`].
    pub fn mended(&mut self, answer: String) {
        let Some(call) = self.at(&[Stage::Mending, Stage::Talking]) else {
            return;
        };
        let turn = call.turn;
        self.tell(Say::Mended { turn, answer });
    }

    /// When [`Calls::tick`] has something to do, if nothing else happens.
    #[must_use]
    pub fn wait(&self) -> Option<Instant> {
        let call = self.call.as_ref()?;
        [call.until, call.again].into_iter().flatten().min()
    }

    /// It is `now`.
    pub fn tick(&mut self, now: Instant) {
        self.over.retain(|(_, until)| *until > now);
        self.rings.retain(|(_, until)| *until > now);
        let Some(call) = &self.call else { return };
        if call.until.is_none_or(|until| now < until) {
            if call.again.is_some_and(|again| now >= again) {
                self.try_again(now);
            }
            return;
        }
        match call.stage {
            Stage::Calling => {
                self.tell(Say::Stop { taken: false });
                self.finish(now, End::Nobody, true);
            }
            // Whoever called writes the line about it.
            Stage::Ringing => self.finish(now, End::Nobody, false),
            _ => {
                self.tell(Say::Ends);
                self.finish(now, End::Lost, false);
            }
        }
    }

    /// A letter from `from`, who may call and is who they say they are.
    pub fn hear(&mut self, now: Instant, from: &Device, letter: &[u8]) {
        self.tick(now);
        if letter.len() > MOST || from.tag == self.tag {
            return;
        }
        let Ok((letter, [])) = postcard::take_from_bytes::<Letter>(letter) else {
            return;
        };
        if letter.version != VERSION || self.over.iter().any(|(id, _)| *id == letter.call) {
            return;
        }
        if let Say::Ring { film, offer } = letter.say {
            self.rung(now, from, letter.call, film, offer);
            return;
        }
        let of_it = self
            .call
            .as_ref()
            .is_some_and(|call| call.id == letter.call && call.with.contains(from));
        if of_it {
            self.told(now, from, letter.say);
        } else if matches!(letter.say, Say::Stop { .. } | Say::Ends) {
            // It overtook its own ring.
            self.forget(now, letter.call);
        }
    }

    fn rung(&mut self, now: Instant, from: &Device, id: Uuid, film: bool, offer: String) {
        if self
            .rings
            .iter()
            .filter(|(tag, _)| *tag == from.tag)
            .count()
            >= MOST_RINGS
        {
            return;
        }
        if self.rings.len() < MOST_REMEMBERED {
            self.rings
                .push_back((from.tag, now + Duration::from_secs(60)));
        }
        let (mut meet, mut film) = (false, film);
        if let Some(call) = &self.call {
            if call.id == id {
                return;
            }
            let both = call.stage == Stage::Calling
                && call.with.iter().any(|device| device.tag == from.tag);
            if !both {
                let to = vec![from.clone()];
                if !self.hidden {
                    self.tell_of(id, to, Say::No(No::Busy));
                }
                return;
            }
            // Both called each other at once. One of the two calls stands,
            // and both ends pick the same.
            if self.tag < from.tag {
                return;
            }
            let own = call.id;
            film &= call.film;
            self.forget(now, own);
            meet = true;
        }
        self.call = Some(Call {
            offer: offer.clone(),
            ..Call::new(id, Stage::Ringing, film, vec![from.clone()], now)
        });
        if meet {
            self.orders.push_back(Order::Meet(offer));
        } else {
            if !self.hidden {
                self.tell(Say::Rings);
            }
            self.orders.push_back(Order::Ringing {
                tag: from.tag,
                film,
            });
        }
    }

    fn told(&mut self, now: Instant, from: &Device, say: Say) {
        let Some(call) = &mut self.call else { return };
        match (say, call.stage) {
            (Say::Rings, Stage::Calling) => self.orders.push_back(Order::Reached),
            (Say::Takes { answer }, Stage::Calling) => {
                call.stage = Stage::Joining;
                call.until = Some(now + JOINS);
                let id = call.id;
                let mut others = std::mem::replace(&mut call.with, vec![from.clone()]);
                others.retain(|device| device != from);
                let early = std::mem::take(&mut call.early);
                let places = std::mem::take(&mut call.places);
                if !others.is_empty() {
                    self.tell_of(id, others, Say::Stop { taken: true });
                }
                self.here(&places);
                self.orders.push_back(Order::Settle(answer));
                self.places_for_the_line(early);
            }
            (Say::No(no), Stage::Calling) => {
                // Another device may still take it, unless a person said no.
                call.with.retain(|device| device != from);
                if no == No::Busy && !call.with.is_empty() {
                    return;
                }
                let (end, missed) = match no {
                    No::Declined => (End::Declined, false),
                    No::Busy => (End::Busy, true),
                };
                let tag = from.tag;
                if !call.with.is_empty() {
                    self.tell(Say::Stop { taken: true });
                }
                if missed {
                    let film = self.call.as_ref().is_some_and(|call| call.film);
                    self.orders.push_back(Order::Missed { tag, film });
                }
                self.finish(now, end, false);
            }
            (Say::Stop { taken }, Stage::Ringing) => {
                let end = if taken { End::Elsewhere } else { End::HungUp };
                self.finish(now, end, false);
            }
            (Say::Ends, _) => self.finish(now, End::HungUp, false),
            (Say::Places(places), Stage::Calling | Stage::Ringing) => {
                let free = (3 * MOST_PLACES).saturating_sub(call.early.len());
                call.early.extend(places.into_iter().take(free));
            }
            (Say::Places(places), _) => self.places_for_the_line(places),
            (Say::Mend { turn, offer }, Stage::Talking | Stage::Mending) if !call.own => {
                // Only the newest counts.
                if turn.wrapping_sub(call.turn).wrapping_sub(1) < 100 && call.may_ask(now) {
                    call.turn = turn;
                    self.orders.push_back(Order::Mend(offer));
                }
            }
            (Say::Deaf, Stage::Talking) if call.own => {
                if call.may_ask(now) {
                    self.down(now);
                }
            }
            (Say::Mended { turn, answer }, Stage::Mending | Stage::Talking)
                if call.own && turn == call.turn =>
            {
                self.orders.push_back(Order::Mended(answer));
            }
            _ => {}
        }
    }

    fn at(&mut self, stages: &[Stage]) -> Option<&mut Call> {
        self.call
            .as_mut()
            .filter(|call| stages.contains(&call.stage))
    }

    fn places_for_the_line(&mut self, places: Vec<String>) {
        if !places.is_empty() {
            self.orders.push_back(Order::Places(places));
        }
    }

    fn tell(&mut self, say: Say) {
        if let Some(call) = &self.call {
            let (id, with) = (call.id, call.with.clone());
            self.tell_of(id, with, say);
        }
    }

    fn tell_of(&mut self, call: Uuid, to: Vec<Device>, say: Say) {
        let letter = Letter {
            version: VERSION,
            call,
            say,
        };
        // One that is too long would be refused anyway, and the call then
        // ends by its time.
        if let Ok(letter) = postcard::to_allocvec(&letter)
            && letter.len() <= MOST
            && !to.is_empty()
        {
            self.orders.push_back(Order::Tell { to, letter });
        }
    }

    fn forget(&mut self, now: Instant, id: Uuid) {
        if self.over.len() >= MOST_REMEMBERED {
            self.over.pop_front();
        }
        self.over.push_back((id, now + REMEMBERED));
    }

    fn finish(&mut self, now: Instant, end: End, missed: bool) {
        let Some(call) = self.call.take() else { return };
        self.forget(now, call.id);
        if let Some(device) = call.with.first().filter(|_| missed) {
            self.orders.push_back(Order::Missed {
                tag: device.tag,
                film: call.film,
            });
        }
        self.orders.push_back(Order::Over(end));
    }
}

#[cfg(test)]
mod tests;
