//! A call as a whole, at one end of it: the steps ([`crate::ring`]), the line
//! ([`crate::wire`]) and the voices ([`crate::voice`]), so that whoever runs
//! it only has to carry letters, packets and sound.
//!
//! It opens no socket, reads no clock and knows no device. After each call of
//! one of its functions [`Talk::poll`] is asked until it says how long to
//! wait.

use std::{
    collections::VecDeque,
    net::SocketAddr,
    time::{Duration, Instant},
};

use uuid::Uuid;

use crate::{
    ring::{Calls, Device, End, Order, Stage},
    voice::{Account, Care, Ear, FRAME, Losses, Mouth, Packet, Plan, STEP, Treatment},
    wire::{Coding, Film, Happens, Health, Note, Place, Sound, Wire},
};

/// How a voice goes out before anything is known of the line.
const FIRST: Plan = Plan {
    bits: 32_000,
    loss: 0.0,
    near: false,
    copies: false,
    sketch: 0,
};
/// What a voice with its copies takes at most, in bits a second.
const VOICE: u64 = 190_000;
/// The voice never stops, not even of who says nothing. After so long without
/// any of it the way is taken for broken.
const DEAF: Duration = Duration::from_millis(2_500);
/// What still arrives this soon after the way broke came over the old one.
const LATE: Duration = Duration::from_millis(500);
/// When the library had no reason to wait for anything.
const IDLE: Duration = Duration::from_millis(500);

/// What whoever runs the call is to do, or to know.
#[derive(Debug)]
pub enum Deed {
    /// Seal this letter for these devices, and send it.
    Tell {
        /// All of one person.
        to: Vec<Device>,
        /// What to seal.
        letter: Vec<u8>,
    },
    /// Send this datagram.
    Send {
        /// The own address it leaves from.
        from: SocketAddr,
        /// Where it goes.
        to: SocketAddr,
        /// The datagram.
        bytes: Vec<u8>,
    },
    /// Give all own addresses to [`Talk::here`], now and again when one more
    /// is known.
    Places,
    /// The call stands here now; none goes on at `None`.
    Stage(Option<Stage>),
    /// Somebody calls. [`Talk::take`] or [`Talk::leave`] answers.
    Ringing {
        /// Their tag.
        tag: u32,
        /// They would like to be seen.
        film: bool,
    },
    /// A picture of the other side.
    Film(Film),
    /// The other side cannot go on from the last picture: the next one has to
    /// stand for itself.
    Fresh,
    /// It rings at the other side.
    Reached,
    /// It is over.
    Over(End),
    /// Leave a line for them that they missed a call.
    Missed {
        /// Their tag.
        tag: u32,
        /// With pictures.
        film: bool,
    },
    /// Nothing more until then: call [`Talk::tick`] at that time.
    Wait(Instant),
}

/// How the call does, for those who want to know.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    /// Of the line.
    pub health: Health,
    /// Bits a second it carries.
    pub room: u64,
    /// What of them the own voice leaves for pictures.
    pub spare: u64,
    /// Of the other side's voice.
    pub voice: Account,
    /// What the other side says of itself.
    pub theirs: Note,
}

/// What becomes of the other side's pictures at this end. Each is as in
/// [`Note`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sight {
    /// The longer side of the largest picture that helps, in 16 pixels.
    pub side: u8,
    /// How many a second this end keeps up with.
    pub pace: u8,
    /// How much later than the voice they are seen, in 4 ms.
    pub late: u8,
    /// The last one that could be read.
    pub seen: u16,
}

/// How many packets went missing, and how many of them in a row, by the gaps
/// between what arrives. What the library counts misses every packet between
/// two of its reports, which for a voice alone is most of them.
#[derive(Default)]
struct Gaps {
    /// The highest number so far, and the one before the last datagram.
    highest: Option<u16>,
    before: Option<u16>,
    count: u32,
    missing: u32,
    /// How many there should have been.
    all: u32,
}

impl Gaps {
    fn take(&mut self, number: u16) {
        let later = |last: u16| number.wrapping_sub(last) as i16 > 0;
        if self.highest.is_none_or(later) {
            self.highest = Some(number);
        }
    }

    /// A datagram was read to its end. What it brought of earlier packets
    /// fills gaps, but those were lost all the same.
    fn read(&mut self) {
        if let (Some(before), Some(highest)) = (self.before, self.highest) {
            let new = highest.wrapping_sub(before).min(50);
            let missing = new.saturating_sub(1);
            self.all += u32::from(new);
            if missing > 0 {
                self.count += 1;
                self.missing += u32::from(missing);
            }
        }
        self.before = self.highest;
    }

    /// Since the last time: the mean length of a gap, and the share that went
    /// missing in parts of 255, both rounded up.
    fn tell(&mut self) -> (u8, u8) {
        let run = self.missing.div_ceil(self.count.max(1)).min(50);
        let lost = (self.missing * 255).div_ceil(self.all.max(1)).min(255);
        (self.count, self.missing, self.all) = (0, 0, 0);
        (run as u8, lost as u8)
    }
}

/// What there is only while a line is there.
struct Line {
    wire: Box<Wire>,
    mouth: Box<Mouth>,
    ear: Ear,
    care: Care,
    gaps: Gaps,
    plan: Plan,
    /// Samples said so far.
    at: u64,
    state: State,
    note: Note,
    /// The second is over, and the plan is to be looked at.
    due: bool,
    wait: Option<Instant>,
    /// When the last of the voice came, or the two ends found each other.
    heard: Instant,
    /// When the way broke.
    broke: Instant,
}

impl Line {
    fn new(now: Instant, mut wire: Wire, own: &Own) -> Option<Self> {
        wire.want(VOICE + own.film.unwrap_or_default());
        let mut mouth = Box::new(Mouth::new(own.treatment, FIRST).ok()?);
        mouth.mute(own.mute);
        Some(Self {
            wire: Box::new(wire),
            mouth,
            ear: Ear::new(),
            care: Care::default(),
            gaps: Gaps::default(),
            plan: FIRST,
            at: 0,
            state: State::default(),
            note: Note {
                mute: own.mute,
                film: own.film.is_some(),
                ..Note::default()
            },
            due: false,
            wait: None,
            heard: now,
            broke: now,
        })
    }

    fn hear(&mut self, sound: &Sound) {
        self.gaps.take(sound.number);
        self.ear.take(Packet {
            number: sound.number,
            at: sound.at,
            bytes: &sound.bytes,
        });
    }

    /// Looks at how the voice goes out. Whether the line was told something.
    fn look(&mut self) -> bool {
        if !std::mem::take(&mut self.due) {
            return false;
        }
        let share = |lost: u8| f32::from(lost) / 255.;
        (self.note.run, self.note.lost) = self.gaps.tell();
        self.note.breaks = self.ear.breaks();
        let counted = self.state.health.loss.unwrap_or_default();
        let loss = counted.max(share(self.state.theirs.lost));
        self.state.health.loss = Some(loss.max(share(self.note.lost)));
        let losses = Losses {
            share: loss,
            run: f32::from(self.state.theirs.run),
            breaks: self.state.theirs.breaks,
        };
        let plan = self.care.look(self.state.room, self.note.film, losses);
        // A setting the library refuses leaves it as it was.
        if plan != self.plan && self.mouth.suit(plan).is_ok() {
            self.wire.repeat(plan.copies);
            self.plan = plan;
        }
        self.wire.note(self.note);
        true
    }
}

/// What the player has switched, also for the next call.
#[derive(Default)]
struct Own {
    treatment: Treatment,
    mute: bool,
    /// The camera is on, and its pictures take so many bits a second at most.
    film: Option<u64>,
}

/// The calls at one end.
pub struct Talk {
    calls: Calls,
    codings: Vec<Coding>,
    own: Own,
    line: Option<Line>,
    deeds: VecDeque<Deed>,
    stage: Option<Stage>,
}

impl Talk {
    /// For the account with this tag, on a machine that can read and write
    /// pictures in these codings.
    #[must_use]
    pub fn new(tag: u32, codings: &[Coding]) -> Self {
        Self {
            calls: Calls::new(tag),
            codings: codings.to_vec(),
            own: Own::default(),
            line: None,
            deeds: VecDeque::new(),
            stage: None,
        }
    }

    /// What is done to the own voice, from the next call on.
    pub fn treat(&mut self, treatment: Treatment) {
        self.own.treatment = treatment;
    }

    /// Whether the account shows itself as away. Nobody who rings then learns
    /// from this device that it is there, until the call is taken.
    pub fn hide(&mut self, hidden: bool) {
        self.calls.hide(hidden);
    }

    /// Where the call stands. Whoever does as [`Deed::Stage`] says knows it
    /// already.
    #[must_use]
    pub fn stage(&self) -> Option<Stage> {
        self.calls.stage()
    }

    /// The call's name, the same at both ends.
    #[must_use]
    pub fn id(&self) -> Option<Uuid> {
        self.calls.id()
    }

    /// Who the call is with.
    #[must_use]
    pub fn with(&self) -> Option<u32> {
        self.calls.with()
    }

    /// Calls a person on all their devices. `false` when that cannot be.
    pub fn ring(&mut self, now: Instant, id: Uuid, devices: Vec<Device>, film: bool) -> bool {
        if self.calls.stage().is_some() {
            return false;
        }
        // The line can always carry pictures, so that a camera can be
        // switched on later.
        let Ok((wire, offer)) = Wire::call(now, &self.codings) else {
            return false;
        };
        let Some(line) = Line::new(now, wire, &self.own) else {
            return false;
        };
        if !self.calls.ring(now, id, devices, film, offer) {
            return false;
        }
        self.line = Some(line);
        self.deeds.push_back(Deed::Places);
        true
    }

    /// Takes the call that rings here.
    pub fn take(&mut self, now: Instant) -> bool {
        let Some(offer) = self.calls.offer().map(str::to_owned) else {
            return false;
        };
        self.answer(now, &offer)
    }

    fn answer(&mut self, now: Instant, offer: &str) -> bool {
        let line = Wire::answer(now, &self.codings, offer)
            .ok()
            .and_then(|(wire, answer)| Some((Line::new(now, wire, &self.own)?, answer)));
        let Some((line, answer)) = line else {
            self.calls.leave(now);
            return false;
        };
        self.line = Some(line);
        self.deeds.push_back(Deed::Places);
        self.calls.take(now, answer)
    }

    /// Ends whatever goes on: declines, takes the own ring back or hangs up.
    pub fn leave(&mut self, now: Instant) {
        self.calls.leave(now);
    }

    /// Switches the microphone off or on, also for the next call.
    pub fn mute(&mut self, mute: bool) {
        self.own.mute = mute;
        if let Some(line) = &mut self.line {
            line.mouth.mute(mute);
            line.note.mute = mute;
            line.wire.note(line.note);
        }
    }

    /// The camera is on, and its pictures would like so many bits a second at
    /// most; or it is off. The other side is told, also in the next call.
    pub fn film(&mut self, most: Option<u64>) {
        self.own.film = most;
        if let Some(line) = &mut self.line {
            line.wire.want(VOICE + most.unwrap_or_default());
            line.note.film = most.is_some();
            line.wire.note(line.note);
        }
    }

    /// How both sides can code pictures, the best first. None before they
    /// hear each other.
    #[must_use]
    pub fn codings(&mut self) -> Vec<Coding> {
        let line = self.line.as_mut();
        line.map_or_else(Vec::new, |line| line.wire.codings())
    }

    /// Sends a picture of the own camera, taken at `at` (1/90 000 s). Whether
    /// it went out: none does while the camera counts as off or the line is
    /// down, and the next one has to stand for itself.
    pub fn show(&mut self, now: Instant, at: u64, coding: Coding, picture: &[u8]) -> bool {
        if self.own.film.is_none() || self.calls.stage() != Some(Stage::Talking) {
            return false;
        }
        let Some(line) = &mut self.line else {
            return false;
        };
        if line.wire.show(now, at, coding, picture).is_err() {
            self.calls.leave(now);
            return false;
        }
        true
    }

    /// Tells the other side what becomes of its pictures here.
    pub fn watch(&mut self, sight: Sight) {
        if let Some(line) = &mut self.line {
            let Sight {
                side,
                pace,
                late,
                seen,
            } = sight;
            line.note = Note {
                side,
                pace,
                late,
                seen,
                ..line.note
            };
            line.wire.note(line.note);
        }
    }

    /// Asks the other side for a picture that stands for itself.
    pub fn ask_fresh(&mut self) {
        if let Some(line) = &mut self.line {
            line.wire.ask_fresh();
        }
    }

    /// A letter from `from`, who may call and is who they say they are.
    pub fn letter(&mut self, now: Instant, from: &Device, letter: &[u8]) {
        self.calls.hear(now, from, letter);
    }

    /// This end can be reached there.
    pub fn here(&mut self, places: &[(SocketAddr, Place)]) {
        let Some(line) = &mut self.line else { return };
        let told: Vec<String> = places
            .iter()
            .filter_map(|(address, place)| line.wire.here(*address, *place))
            .collect();
        if !told.is_empty() {
            self.calls.here(&told);
        }
    }

    /// This end moved to another network: its addresses are no more.
    pub fn moved(&mut self, now: Instant) {
        self.broken(now);
    }

    fn broken(&mut self, now: Instant) {
        if let Some(line) = &mut self.line {
            line.broke = now;
        }
        self.calls.down(now);
    }

    fn up(&mut self, now: Instant) {
        if let Some(line) = &mut self.line {
            line.heard = now;
        }
        self.calls.up();
    }

    /// When the way is taken for broken if nothing of the voice comes.
    fn deaf(&self) -> Option<Instant> {
        let line = self.line.as_ref()?;
        (self.calls.stage() == Some(Stage::Talking)).then_some(line.heard + DEAF)
    }

    /// A datagram came from `from` at the own address `to`.
    pub fn packet(&mut self, now: Instant, from: SocketAddr, to: SocketAddr, bytes: &[u8]) {
        let Some(line) = &mut self.line else { return };
        if line.wire.hear(now, from, to, bytes).is_err() {
            self.calls.leave(now);
        }
    }

    /// Takes 10 ms of the microphone, and what the loudspeaker played
    /// meanwhile. What stands in `heard` afterwards is the cleaned voice.
    pub fn say(&mut self, now: Instant, heard: &mut [f32; STEP], played: &[f32; STEP]) {
        let Some(line) = &mut self.line else { return };
        // A frame that cannot be coded is one that went missing.
        let Ok(packet) = line.mouth.hear(heard, played) else {
            return;
        };
        let Some(packet) = packet else { return };
        let at = line.at;
        line.at += FRAME as u64;
        if line.wire.say(now, at, packet).is_err() {
            self.calls.leave(now);
        }
    }

    /// The next 10 ms of the other side's voice. Silence when nobody is there.
    pub fn give(&mut self, out: &mut [f32; STEP]) {
        match &mut self.line {
            Some(line) if self.stage == Some(Stage::Talking) => line.ear.give(out),
            // What is left of the last words sounds on while a line that
            // broke is mended, and then fades by itself.
            Some(line) if self.stage == Some(Stage::Mending) => line.ear.give(out),
            _ => out.fill(0.0),
        }
    }

    /// Whether somebody speaks into the own microphone, be it off or not.
    #[must_use]
    pub fn speaks(&self) -> bool {
        self.line.as_ref().is_some_and(|line| line.mouth.speaks())
    }

    /// What the microphone needs, for [`Treatment::gain`] of the next call.
    #[must_use]
    pub fn gain(&self) -> Option<f32> {
        self.line.as_ref().map(|line| line.mouth.gain())
    }

    /// How the call does.
    #[must_use]
    pub fn state(&self) -> Option<State> {
        let line = self.line.as_ref()?;
        Some(State {
            voice: line.ear.account(),
            spare: line.state.room.saturating_sub(line.plan.takes()),
            ..line.state
        })
    }

    /// It is `now`.
    pub fn tick(&mut self, now: Instant) {
        self.calls.tick(now);
        if let Some(line) = &mut self.line
            && line.wait.is_none_or(|wait| wait <= now)
            && line.wire.tick(now).is_err()
        {
            self.calls.leave(now);
        }
        if self.deaf().is_some_and(|deaf| deaf <= now) {
            self.broken(now);
        }
    }

    /// What is to be done next.
    pub fn poll(&mut self, now: Instant) -> Deed {
        loop {
            if let Some(deed) = self.deeds.pop_front() {
                return deed;
            }
            if let Some(deed) = self.carry(now) {
                return deed;
            }
            if let Some(order) = self.calls.order() {
                self.obey(now, order);
                continue;
            }
            let stage = self.calls.stage();
            if stage != self.stage {
                self.stage = stage;
                return Deed::Stage(stage);
            }
            let wire = self.line.as_ref().and_then(|line| line.wait);
            let wait = [wire, self.calls.wait(), self.deaf()];
            let wait = wait.into_iter().flatten().min();
            return Deed::Wait(wait.unwrap_or(now + IDLE));
        }
    }

    /// What the line wants, until it wants nothing more.
    fn carry(&mut self, now: Instant) -> Option<Deed> {
        while let Some(line) = &mut self.line {
            let Ok(happens) = line.wire.poll() else {
                self.line = None;
                self.calls.leave(now);
                break;
            };
            match happens {
                Happens::Send { from, to, bytes } => return Some(Deed::Send { from, to, bytes }),
                Happens::Wait(until) => {
                    line.wait = Some(until);
                    line.gaps.read();
                    if !line.look() {
                        break;
                    }
                }
                Happens::Up => self.up(now),
                Happens::Down => self.broken(now),
                Happens::Over => {
                    self.line = None;
                    self.calls.leave(now);
                }
                Happens::Sound(sound) => {
                    line.hear(&sound);
                    line.heard = now;
                    // A way that only stood still needs no mending.
                    if now >= line.broke + LATE {
                        self.calls.up();
                    }
                }
                Happens::Room(room) => line.state.room = room,
                Happens::Health(health) => {
                    line.state.health = health;
                    line.due = true;
                }
                Happens::Note(note) => line.state.theirs = note,
                Happens::Film(film) => return Some(Deed::Film(film)),
                Happens::Fresh => return Some(Deed::Fresh),
            }
        }
        None
    }

    fn obey(&mut self, now: Instant, order: Order) {
        match order {
            Order::Tell { to, letter } => self.deeds.push_back(Deed::Tell { to, letter }),
            Order::Ringing { tag, film } => self.deeds.push_back(Deed::Ringing { tag, film }),
            Order::Reached => self.deeds.push_back(Deed::Reached),
            Order::Missed { tag, film } => self.deeds.push_back(Deed::Missed { tag, film }),
            Order::Meet(offer) => {
                self.answer(now, &offer);
            }
            Order::Places(places) => {
                if let Some(line) = &mut self.line {
                    for place in places {
                        line.wire.there(&place);
                    }
                }
            }
            Order::Settle(answer) | Order::Mended(answer) => {
                let line = self.line.as_mut();
                if line.is_none_or(|line| line.wire.settle(&answer).is_err()) {
                    self.calls.leave(now);
                }
            }
            Order::Again => {
                if let Some(Ok(offer)) = self.line.as_mut().map(|line| line.wire.again()) {
                    self.calls.mend(offer);
                    self.deeds.push_back(Deed::Places);
                }
            }
            Order::Mend(offer) => {
                let answer = self.line.as_mut().map(|line| line.wire.again_too(&offer));
                if let Some(Ok(answer)) = answer {
                    self.calls.mended(answer);
                    self.deeds.push_back(Deed::Places);
                }
            }
            Order::Over(end) => {
                if let Some(mut line) = self.line.take()
                    && line.wire.end().is_ok()
                {
                    // Its last packets tell the other side at once.
                    while let Ok(Happens::Send { from, to, bytes }) = line.wire.poll() {
                        self.deeds.push_back(Deed::Send { from, to, bytes });
                    }
                }
                self.deeds.push_back(Deed::Over(end));
            }
        }
    }
}

#[cfg(test)]
mod tests;
