//! Pictures of a camera in, packets out.
//!
//! Scaling happens where the picture comes from and coding on a thread of its
//! own, which takes the newest picture each time: one that waits while another
//! comes is left out and not sent late. A new encoder is opened beside the
//! running one, so that another size costs no gap.

mod end;

use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::JoinHandle,
    time::{Duration, Instant},
};

use super::{
    Aim, Coder,
    colours::{Colours, settle},
    mark::Sent,
    thin::thin,
};
use crate::{
    Codec, Size,
    encode::Refused,
    view::{Colour, Plane, Samples, Surface, bytes, show, within},
};

/// What the pictures should be from now on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wish {
    /// Their longer side at most.
    pub side: u32,
    /// How many a second at most.
    pub rate: u32,
    /// Bits in a second.
    pub bits: u32,
}

/// What a camera saw: its light, and its colours in pairs of blue and red
/// difference, half as wide and half as high.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    /// Pixels in a line and lines, both even.
    pub size: (u32, u32),
    /// The light, `size.0` bytes in each line.
    pub bright: Lines<'a>,
    /// The colours, as many bytes in each of half as many lines.
    pub colour: Lines<'a>,
    /// What the numbers stand for.
    pub colours: Colours,
    /// When it was taken, in microseconds of any clock.
    pub at: u64,
}

/// Lines of bytes, each `stride` after the one before. Behind the last one
/// nothing needs to follow.
#[derive(Clone, Copy, Debug)]
pub struct Lines<'a> {
    /// All of them.
    pub bytes: &'a [u8],
    /// Bytes from one line to the next.
    pub stride: usize,
}

impl Lines<'_> {
    /// Whether there are so many of this length.
    fn hold(self, wide: u32, high: u32) -> bool {
        let (wide, high) = (wide as usize, high as usize);
        let before = high
            .checked_sub(1)
            .and_then(|high| high.checked_mul(self.stride));
        let needed = before.and_then(|before| before.checked_add(wide));
        wide <= self.stride && needed.is_some_and(|needed| needed <= self.bytes.len())
    }
}

/// A picture on its way to the other side.
#[derive(Debug)]
pub struct Packet {
    /// What goes over the line. [`super::mark::Mark::read`] takes its mark
    /// off.
    pub coded: Vec<u8>,
    /// When it was taken, as [`Sender::push`] was told.
    pub at: u64,
    /// What it is coded in.
    pub size: Size,
    /// Which one of the call it is.
    pub number: u32,
    /// It stands for itself.
    pub key: bool,
    /// Nobody misses it: the first one to leave out.
    pub loose: bool,
    /// How long scaling and coding had to do. Beyond the time between two
    /// pictures this machine does not keep up.
    pub busy: Duration,
    /// From the camera's picture to this, with the time it waited.
    pub took: Duration,
}

/// A camera's picture in the size it is coded in.
struct Picture {
    nv12: Vec<u8>,
    size: Size,
    /// The size it should have.
    goal: Size,
    wish: Wish,
    at: u64,
    came: Instant,
    busy: Duration,
}

#[derive(Default)]
struct State {
    wish: Option<Wish>,
    /// The size the encoder takes until the next one is open.
    now: Option<Size>,
    /// The next picture counts from here on, in microseconds.
    due: Option<u64>,
    next: Option<Picture>,
    /// Memory of pictures that are done.
    free: Vec<Vec<u8>>,
    said: Option<u16>,
    mend: bool,
    anew: bool,
    end: bool,
    broken: Option<Refused>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// How an encoder is opened.
type Open = dyn Fn(Codec, Aim) -> Result<Box<dyn Coder>, Refused> + Send + Sync;

/// Codes what a camera sees for as long as it lives.
pub struct Sender {
    shared: Arc<Shared>,
    codec: Codec,
}

impl Sender {
    /// Hands each packet to `out`, on a thread of its own. Nothing is coded
    /// before the first [`Self::wish`]. The pictures have the numbers from
    /// `first` on: higher ones than any earlier sender of the same call gave,
    /// or the other side takes them for late.
    pub fn start(codec: Codec, first: u32, out: impl FnMut(Packet) + Send + 'static) -> Self {
        Self::with(codec, first, Arc::new(end::open), out)
    }

    fn with(
        codec: Codec,
        first: u32,
        open: Arc<Open>,
        out: impl FnMut(Packet) + Send + 'static,
    ) -> Self {
        let shared = Arc::<Shared>::default();
        end::tell(Arc::downgrade(&shared));
        let mut work = Work {
            shared: shared.clone(),
            codec,
            open,
            sent: Sent::from(first, 0),
            now: None,
            next: None,
            size: None,
            refused: None,
            unheard: None,
            missed: 0,
            purse: Purse::default(),
            out,
        };
        let run = move || {
            let broken = work.run().err();
            let mut state = work.shared.state();
            (state.broken, state.end) = (broken, true);
        };
        let thread = std::thread::Builder::new().name("call-pictures".into());
        if thread.spawn(run).is_err() {
            let (what, code) = ("a thread", 0);
            let mut state = shared.state();
            (state.broken, state.end) = (Some(Refused { what, code }), true);
        }
        Self { shared, codec }
    }

    /// From the next picture on; none at all with `None`.
    pub fn wish(&self, wish: Option<Wish>) {
        self.shared.state().wish = wish.filter(|wish| wish.rate > 0 && wish.bits > 0);
    }

    /// Takes a camera's picture and is done with it when this returns. Says
    /// whether it is coded, unless a newer one comes first.
    pub fn push(&self, seen: &Seen<'_>) -> bool {
        let (size, at) = (seen.size, seen.at);
        let came = Instant::now();
        let (to, goal, wish, mut room) = {
            let mut state = self.shared.state();
            let Some(wish) = state.wish.filter(|_| !state.end) else {
                return false;
            };
            let Some(goal) = fits(size, wish.side, self.codec) else {
                return false;
            };
            let whole = seen.bright.hold(size.0, size.1) && seen.colour.hold(size.0, size.1 / 2);
            if !whole || !state.turn(at, wish.rate) {
                return false;
            }
            let now = state.now.filter(|now| part(size, *now).is_some());
            (
                now.unwrap_or(goal),
                goal,
                wish,
                state.free.pop().unwrap_or_default(),
            )
        };
        let Some(part) = part(size, to) else {
            return false;
        };
        let to_ = (to.wide, to.high);
        room.resize(bytes(to_), 0);
        show(&part.of(seen), to_, &mut room);
        settle(&mut room, to_, seen.colours);
        let picture = Picture {
            nv12: room,
            size: to,
            goal,
            wish,
            at,
            came,
            busy: came.elapsed(),
        };
        let mut state = self.shared.state();
        if let Some(late) = state.next.replace(picture) {
            state.free.push(late.nv12);
        }
        drop(state);
        self.shared.wake.notify_one();
        true
    }

    /// What the other side read last, as [`super::mark::Had::last`] says it.
    pub fn arrived(&self, said: u16) {
        self.shared.state().said = Some(said);
    }

    /// The other side misses something: the next picture is made from one that
    /// it has, or stands for itself.
    pub fn mend(&self) {
        self.shared.state().mend = true;
    }

    /// The other side has nothing: the next picture stands for itself.
    pub fn anew(&self) {
        self.shared.state().anew = true;
    }

    /// Why nothing comes any more.
    pub fn broken(&self) -> Option<Refused> {
        self.shared.state().broken
    }
}

impl Drop for Sender {
    /// The encoder closes by itself, which may take a while. The packet of a
    /// picture that it is at still comes.
    fn drop(&mut self) {
        self.shared.state().end = true;
        self.shared.wake.notify_one();
    }
}

impl State {
    /// Whether a picture of this time is one of so many a second.
    fn turn(&mut self, at: u64, rate: u32) -> bool {
        let every = 1_000_000 / u64::from(rate);
        // A camera is not exactly on time, and a clock may be set anew.
        let early = (every / 4).min(10_000);
        let due = self.due.filter(|due| at.abs_diff(*due) <= 2 * every);
        if due.is_some_and(|due| at + early < due) {
            return false;
        }
        self.due = Some(due.unwrap_or(at) + every);
        true
    }
}

/// What a camera saw, so small that no side is longer than `side`, and in the
/// colours of every other picture here: for whoever sits in front of it. It
/// goes to `room`. None if there is no such picture.
pub fn small(seen: &Seen<'_>, side: u32, room: &mut Vec<u8>) -> Option<(u32, u32)> {
    let (wide, high) = seen.size;
    let whole = seen.bright.hold(wide, high) && seen.colour.hold(wide, high / 2);
    if !whole || wide == 0 || high == 0 || (wide | high) % 2 != 0 {
        return None;
    }
    let to = within(seen.size, (side, side));
    let all = Part {
        from: (0, 0),
        size: (wide as usize, high as usize),
    };
    room.resize(bytes(to), 0);
    show(&all.of(seen), to, room);
    settle(room, to, seen.colours);
    Some(to)
}

/// The size in which a camera's picture goes out: its shape, as nearly as
/// whole blocks allow. None if that is no size for a picture.
#[must_use]
pub fn fits(size: (u32, u32), side: u32, codec: Codec) -> Option<Size> {
    // AMD's encoder fills AV1 up to these, and nobody cuts that off again.
    let grain = match codec {
        Codec::Av1 => 64,
        _ => 16,
    };
    let (wide, high) = (u64::from(size.0), u64::from(size.1));
    let long = wide.max(high);
    if wide == 0 || high == 0 || (wide | high) % 2 != 0 {
        return None;
    }
    let most = u64::from(side).min(long);
    let to_wide = (wide * most / long / grain * grain).max(grain);
    let near = (to_wide * high + 8 * wide) / (16 * wide) * 16;
    let to_high = near.clamp(16, (high.min(most) / 16 * 16).max(16));
    Size::new(u32::try_from(to_wide).ok()?, u32::try_from(to_high).ok()?).ok()
}

/// The middle of a picture that has the shape of another size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Part {
    from: (usize, usize),
    size: (usize, usize),
}

/// What of a picture of `size` is shown in `to`. None if it has less than that.
fn part(size: (u32, u32), to: Size) -> Option<Part> {
    let (wide, high) = (u64::from(size.0), u64::from(size.1));
    let (to_wide, to_high) = (u64::from(to.wide), u64::from(to.high));
    if wide < to_wide || high < to_high {
        return None;
    }
    // All of one side, and as much of the other as belongs to it.
    let (part_wide, part_high) = if wide * to_high > high * to_wide {
        ((high * to_wide / to_high).max(to_wide), high)
    } else {
        (wide, (wide * to_high / to_wide).max(to_high))
    };
    let even = |side: u64| (side & !1) as usize;
    Some(Part {
        from: (even((wide - part_wide) / 2), even((high - part_high) / 2)),
        size: (even(part_wide), even(part_high)),
    })
}

impl Part {
    /// Itself, in what a camera saw.
    fn of<'a>(self, seen: &Seen<'a>) -> Surface<'a> {
        let (x, y) = self.from;
        let plane = |lines: Lines<'a>, y: usize| Plane {
            samples: Samples::Eight(&lines.bytes[y * lines.stride + x..]),
            pitch: lines.stride,
        };
        Surface {
            size: self.size,
            bright: plane(seen.bright, y),
            colour: Colour::Pairs(plane(seen.colour, y / 2)),
        }
    }
}

/// Keeps to what was asked for where an encoder spends less: NVIDIA's leaves
/// an eighth of few bits unused.
#[derive(Default)]
struct Purse {
    /// Bits of the last pictures, and how many there should have been.
    spent: VecDeque<(f64, f64)>,
    /// What is asked for beyond that, in hundredths.
    more: u32,
}

/// So many pictures tell what an encoder spends.
const LOOK_BACK: usize = 45;
/// And so much more is asked for at most, in hundredths.
const MORE: u32 = 25;

impl Purse {
    /// A picture of so many bytes went out instead of so many bits.
    fn spend(&mut self, bytes: usize, wish: Wish) {
        let fair = f64::from(wish.bits) / f64::from(wish.rate);
        let bits = f64::from(u32::try_from(bytes).unwrap_or(u32::MAX)) * 8.;
        self.spent.push_back((bits, fair));
        if self.spent.len() < LOOK_BACK {
            return;
        }
        let (spent, fair) = self
            .spent
            .drain(..)
            .fold((0., 0.), |(spent, fair), (a, b)| (spent + a, fair + b));
        // In steps, so that the encoder is not told anew all the time.
        self.more = match spent / fair {
            share if share < 0.97 => (self.more + 4).min(MORE),
            share if share > 1.01 => self.more.saturating_sub(4),
            _ => self.more,
        };
    }

    fn bits(&self, wish: Wish) -> u32 {
        let bits = u64::from(wish.bits) * u64::from(100 + self.more) / 100;
        u32::try_from(bits).unwrap_or(u32::MAX)
    }
}

/// After so many pictures that no encoder takes there is no hope.
const MISSED: u32 = 30;

/// An open encoder and what it was told last, and took.
type Coding = (Box<dyn Coder>, Aim);

/// Closing takes some encoders several pictures' time, so it happens beside.
fn close(coding: Coding) {
    let thread = std::thread::Builder::new().name("call-encoder".into());
    let _ = thread.spawn(move || drop(coding));
}

/// Whether an encoder with one aim spends no more on a picture than another
/// one allows.
fn spares(had: Aim, aim: Aim) -> bool {
    let each = |bits: u32, rate: u32| u64::from(bits) * u64::from(rate);
    had.size == aim.size && each(had.bits, aim.rate) <= each(aim.bits, had.rate)
}

/// What the thread has.
struct Work<F> {
    shared: Arc<Shared>,
    codec: Codec,
    open: Arc<Open>,
    sent: Sent,
    now: Option<Coding>,
    /// The one for another size.
    next: Option<Next>,
    /// The size that pictures should come in from now on.
    size: Option<Size>,
    /// This size is not to be had.
    refused: Option<Size>,
    /// Nor is this aim, and the one before it does as well.
    unheard: Option<Aim>,
    /// So many pictures in a row were of such a size.
    missed: u32,
    purse: Purse,
    out: F,
}

enum Next {
    Opening(Size, JoinHandle<Result<Coding, Refused>>),
    Open(Coding),
}

impl<F: FnMut(Packet)> Work<F> {
    fn run(&mut self) -> Result<(), Refused> {
        while let Some(picture) = self.wait() {
            let free = self.code(picture)?;
            let mut state = self.shared.state();
            // One that waits, one that is made and one that comes.
            if state.free.len() < 3 {
                state.free.push(free);
            }
        }
        Ok(())
    }

    /// The newest picture, and what the other side said until now.
    fn wait(&mut self) -> Option<Picture> {
        let mut state = self.shared.state();
        let picture = loop {
            if state.end {
                return None;
            }
            if let Some(picture) = state.next.take() {
                break picture;
            }
            let woken = self.shared.wake.wait(state);
            state = woken.unwrap_or_else(PoisonError::into_inner);
        };
        if let Some(said) = state.said.take() {
            self.sent.arrived(said);
        }
        if std::mem::take(&mut state.anew) {
            self.sent.arrived(0);
            self.sent.mend();
        }
        if std::mem::take(&mut state.mend) {
            self.sent.mend();
        }
        Some(picture)
    }

    /// Sees to it that the encoder takes this picture, and that another one
    /// is there for the next ones if they should be of another size. False if
    /// this one has a size that is not to be had.
    fn turn(&mut self, picture: &Picture) -> Result<bool, Refused> {
        let Wish { rate, .. } = picture.wish;
        let bits = self.purse.bits(picture.wish);
        let to = |size| Aim { size, rate, bits };
        let (size, aim) = (picture.size, to(picture.size));
        if let Some(Next::Open(coding)) = self.next.take_if(|next| next.takes(size)) {
            self.begin(coding);
        }
        let before = self.now.as_ref().map(|(_, aim)| aim.size);
        let unheard = self.unheard == Some(aim);
        let follows = |(coder, now): &mut Coding| {
            if *now == aim || unheard && spares(*now, aim) {
                return true;
            }
            let able = now.size == size || coder.swift(size);
            let fine = able && coder.aim(aim).is_ok();
            if fine {
                *now = aim;
            }
            fine
        };
        match self.now.take().map(|mut now| (follows(&mut now), now)) {
            Some((true, now)) if before == Some(size) => self.now = Some(now),
            Some((true, now)) => self.begin(now),
            last => match (self.open)(self.codec, aim) {
                // Nothing else could be done meanwhile.
                Ok(coder) => self.begin((coder, aim)),
                Err(refused) => {
                    // What ran until now still does, as it did.
                    let (_, last) = last.ok_or(refused)?;
                    let had = last.1;
                    self.now = Some(last);
                    if spares(had, aim) {
                        self.unheard = Some(aim);
                    } else {
                        // One of its pictures would be of another size, or be
                        // more than there is room for.
                        if had.size != size {
                            self.refused = Some(picture.size);
                        }
                        self.missed += 1;
                        self.shared.state().now = Some(had.size);
                        return if self.missed < MISSED {
                            Ok(false)
                        } else {
                            Err(refused)
                        };
                    }
                }
            },
        }
        self.missed = 0;
        self.prepare(size, to(picture.goal));
        // Before the packet is out, since whoever gets it may ask for more.
        self.shared.state().now = self.size;
        Ok(true)
    }

    /// Gets ready for pictures of another size than this one.
    fn prepare(&mut self, size: Size, aim: Aim) {
        let goal = aim.size;
        if let Some(Next::Opening(size, opening)) = self.next.take_if(|next| next.done()) {
            match opening.join() {
                Ok(Ok(coding)) => self.next = Some(Next::Open(coding)),
                _ => self.refused = Some(size),
            }
        }
        // Meanwhile somebody may have thought better of it.
        let other = |next: &mut Next| matches!(next, Next::Open((_, aim)) if aim.size != goal);
        if let Some(Next::Open(coding)) = self.next.take_if(other) {
            close(coding);
        }
        let swift = |(coder, _): &Coding| coder.swift(goal);
        self.size = match &self.next {
            Some(Next::Open(_)) => Some(goal),
            None if self.now.as_ref().is_some_and(swift) => Some(goal),
            _ => Some(size),
        };
        if self.size == Some(goal) || self.next.is_some() || self.refused == Some(goal) {
            return;
        }
        let (open, codec) = (self.open.clone(), self.codec);
        let open = move || {
            let coder = open(codec, aim)?;
            Ok((coder, aim))
        };
        let thread = std::thread::Builder::new().name("call-encoder".into());
        match thread.spawn(open) {
            Ok(opening) => self.next = Some(Next::Opening(goal, opening)),
            Err(_) => self.refused = Some(goal),
        }
    }

    fn begin(&mut self, coding: Coding) {
        self.sent.anew(coding.0.keeps());
        if let Some(last) = self.now.replace(coding) {
            close(last);
        }
        (self.refused, self.unheard) = (None, None);
    }

    /// Codes a picture and gives its memory back.
    fn code(&mut self, picture: Picture) -> Result<Vec<u8>, Refused> {
        let mut coded = Vec::new();
        let begin = Instant::now();
        if !self.turn(&picture)? {
            return Ok(picture.nv12);
        }
        let mut how = self.sent.next();
        let code = |now: &mut Option<Coding>, how, coded: &mut Vec<u8>| {
            let gone = Refused {
                what: "an encoder",
                code: 0,
            };
            let (coder, _) = now.as_mut().ok_or(gone)?;
            coder.code(&picture.nv12, how, coded)
        };
        let made = if let Ok(made) = code(&mut self.now, how, &mut coded) {
            made
        } else {
            // A driver may have been replaced, or the card was asleep.
            if let Some(last) = self.now.take() {
                close(last);
            }
            coded.clear();
            let _ = self.turn(&picture)?;
            how = self.sent.next();
            code(&mut self.now, how, &mut coded)?
        };
        // Only what goes over the line is spent.
        thin(self.codec, &mut coded);
        self.purse.spend(coded.len(), picture.wish);
        if !coded.is_empty() {
            let number = self.sent.number();
            self.sent.made(how, made).write(self.codec, &mut coded);
            (self.out)(Packet {
                coded,
                at: picture.at,
                size: picture.size,
                number,
                key: made.key,
                loose: made.loose,
                busy: picture.busy + begin.elapsed(),
                took: picture.came.elapsed(),
            });
        }
        Ok(picture.nv12)
    }
}

impl Next {
    fn done(&self) -> bool {
        matches!(self, Self::Opening(_, opening) if opening.is_finished())
    }

    fn takes(&self, size: Size) -> bool {
        matches!(self, Self::Open((_, aim)) if aim.size == size)
    }
}

#[cfg(test)]
mod tests;
