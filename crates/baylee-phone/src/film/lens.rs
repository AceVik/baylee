//! The thread of the own camera.
//!
//! Before each picture it looks at the line and decides how large the picture
//! is and what it may weigh. Then it is made smaller here and coded on the
//! encoder's thread, which gives it to the call's.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use baylee_call::film::ladder::{Ladder, Rest, Signs};
use baylee_call::talk::State;
use baylee_call::wire::Coding;
use baylee_video::apart::Picture;
use baylee_video::live::send::{self, Lines, Packet, Seen, small};

use super::eye::{Eye, Open, Shot, Turned, Wish};
use super::{Glass, Kept, Refused, Said, codec, lock, upright};
use crate::desk::Word;

/// How long a picture is waited for before anything else is looked at.
const WAITS: Duration = Duration::from_millis(100);
/// The longer side of one's own picture on the glass.
const MIRROR: u32 = 640;
/// Nobody gets larger pictures.
const MOST: u32 = 3840;
/// The lines a camera gives at first. Most give no more, and for most calls
/// more would only be made smaller again.
const USUAL: u32 = 1080;
const LARGE: u32 = 2160;
/// So long larger pictures have to be wanted, or too large ones not.
const GROWS: Duration = Duration::from_secs(4);
const SHRINKS: Duration = Duration::from_secs(20);

pub(super) struct Lens {
    pub said: Arc<Mutex<Said>>,
    pub kept: Arc<Mutex<Kept>>,
    pub glass: Arc<Glass>,
    pub words: Sender<Word>,
    pub open: Open,
    pub id: Option<String>,
    pub began: Instant,
}

/// What is coded, and by whom.
struct Sending {
    coding: Coding,
    sender: send::Sender,
}

struct Studio<'a> {
    lens: &'a Lens,
    sending: Option<Sending>,
    /// What nothing here makes.
    unable: Vec<Coding>,
    /// What the line was told that the pictures would like.
    told: u64,
    /// The lines the camera is asked for, and since when others would be
    /// better.
    lines: u32,
    other: Option<Instant>,
    room: Vec<u8>,
}

impl Lens {
    pub(super) fn run(&self) {
        self.films();
        // Nobody sees themselves after they switched it off.
        lock(&self.glass.mirror).picture = None;
    }

    fn films(&self) {
        let mut studio = Studio {
            lens: self,
            sending: None,
            unable: Vec::new(),
            told: 0,
            lines: USUAL,
            other: None,
            room: Vec::new(),
        };
        if self.over() {
            return;
        }
        let gone = match (self.open)(self.id.as_deref(), studio.wish()) {
            Ok(mut eye) => studio.film(&mut *eye),
            Err(gone) => Some(gone),
        };
        lock(&self.said).gone = gone;
    }

    fn over(&self) -> bool {
        lock(&self.said).over
    }
}

impl Studio<'_> {
    fn wish(&self) -> Wish {
        Wish {
            side: self.lines,
            pace: 30,
        }
    }

    /// Goes on until the camera ends, or is to be switched off.
    fn film(&mut self, eye: &mut dyn Eye) -> Option<Refused> {
        while !self.lens.over() {
            let ended = eye.ended();
            if ended.is_some() {
                return ended;
            }
            let (pace, lines) = (eye.pace(), self.lines);
            eye.look(WAITS, &mut |shot| self.take(shot, pace));
            if self.lines != lines {
                eye.wish(self.wish());
            }
        }
        None
    }

    fn take(&mut self, shot: &Shot<'_>, pace: u32) {
        let at = shot.taken.saturating_duration_since(self.lens.began);
        let seen = Seen {
            at: u64::try_from(at.as_micros()).unwrap_or_default(),
            ..shot.seen
        };
        if shot.turned == Turned::No {
            return self.show(&seen, pace);
        }
        let mut room = std::mem::take(&mut self.room);
        if let Some(size) = upright::turn(&seen, shot.turned, &mut room) {
            let (bright, colour) = room.split_at(size.0 as usize * size.1 as usize);
            let lines = |bytes| Lines {
                bytes,
                stride: size.0 as usize,
            };
            self.show(
                &Seen {
                    size,
                    bright: lines(bright),
                    colour: lines(colour),
                    ..seen
                },
                pace,
            );
        }
        self.room = room;
    }

    /// To whoever sits there, and to the other side.
    fn show(&mut self, seen: &Seen<'_>, pace: u32) {
        let mut nv12 = {
            let mut mirror = lock(&self.lens.glass.mirror);
            let old = mirror.picture.take().map(|old| old.nv12);
            old.or_else(|| mirror.spare.take()).unwrap_or_default()
        };
        if let Some(size) = small(seen, MIRROR, &mut nv12) {
            let ms = u32::try_from(seen.at / 1000).unwrap_or(u32::MAX);
            lock(&self.lens.glass.mirror).picture = Some(Picture { ms, size, nv12 });
        }
        let (state, codings, mend, anew) = {
            let mut said = lock(&self.lens.said);
            let (mend, anew) = (
                std::mem::take(&mut said.mend),
                std::mem::take(&mut said.anew),
            );
            (said.state, said.codings.clone(), mend, anew)
        };
        if let Some(sending) = &self.sending {
            if mend {
                sending.sender.mend();
            }
            if anew {
                sending.sender.anew();
            }
        }
        let Some(state) = state else { return };
        if self.ready(&codings) {
            self.send(Instant::now(), seen, pace, &state);
        }
    }

    /// Sees to it that there is an encoder for something both sides can read.
    fn ready(&mut self, codings: &[Coding]) -> bool {
        let broken = |sending: &Sending| sending.sender.broken().is_some();
        if let Some(broken) = self.sending.take_if(|sending| broken(sending)) {
            self.unable.push(broken.coding);
        }
        if let Some(sending) = &self.sending
            && codings.contains(&sending.coding)
        {
            return true;
        }
        let found = codings.iter().find(|coding| !self.unable.contains(coding));
        lock(&self.lens.said).uncoded = found.is_none();
        self.sending = found.map(|coding| self.start(*coding));
        self.sending.is_some()
    }

    fn start(&self, coding: Coding) -> Sending {
        let (kept, words) = (self.lens.kept.clone(), self.lens.words.clone());
        // One that the last encoder is still at may come yet.
        let first = lock(&kept).next + 8;
        let out = move |packet: Packet| {
            {
                let (now, mut kept) = (Instant::now(), lock(&kept));
                let bytes = packet.coded.len();
                if let Some((_, ladder)) = &mut kept.ladder {
                    ladder.sent(now, bytes);
                }
                kept.busy = packet.busy;
                kept.next = kept.next.max(packet.number + 1);
                let size = (packet.size.wide, packet.size.high);
                kept.meter.add(now, bytes, size);
            }
            let _ = words.send(Word::Filmed {
                coding,
                at: packet.at * 9 / 100,
                bytes: packet.coded,
            });
        };
        Sending {
            coding,
            sender: send::Sender::start(codec(coding), first, out),
        }
    }

    fn send(&mut self, now: Instant, seen: &Seen<'_>, pace: u32, state: &State) {
        let Some(Sending { coding, sender }) = &self.sending else {
            return;
        };
        let mut kept = lock(&self.lens.kept);
        let signs = Signs {
            spare: state.spare,
            loss: f32::from(state.theirs.lost) / 255.,
            trip: state.health.trip.unwrap_or_default(),
            busy: kept.busy,
            camera: seen.size,
            pace,
            most: MOST,
            theirs: state.theirs,
        };
        let (old, ladder) = kept
            .ladder
            .get_or_insert_with(|| (*coding, Ladder::new(now, *coding)));
        if old != coding {
            ladder.coding(*coding);
            *old = *coding;
        }
        let goal = ladder.look(now, &signs);
        let wants = ladder.wants(&signs);
        let turn = ladder.turn(now);
        drop(kept);

        // Small changes are not worth a word.
        if wants.abs_diff(self.told) * 16 > wants {
            self.told = wants;
            let _ = self.lens.words.send(Word::Wants(wants));
        }
        lock(&self.lens.said).rests = goal == Err(Rest::Narrow);
        sender.arrived(state.theirs.seen);
        sender.wish(goal.ok().map(|goal| send::Wish {
            side: goal.side,
            rate: goal.rate,
            bits: goal.bits,
        }));
        if turn {
            sender.push(seen);
        }
        let long = seen.size.0.max(seen.size.1);
        let theirs = u32::from(state.theirs.side) * 16;
        let other = match goal {
            Ok(goal) if self.lines < LARGE => goal.side >= long && theirs > long,
            Ok(goal) => goal.side <= 1920,
            Err(_) => self.lines >= LARGE,
        };
        self.zoom(now, other);
    }

    /// Asks the camera for other pictures once that was better for a while.
    fn zoom(&mut self, now: Instant, other: bool) {
        let since = other.then(|| self.other.unwrap_or(now));
        self.other = since;
        let (long, to) = if self.lines < LARGE {
            (GROWS, LARGE)
        } else {
            (SHRINKS, USUAL)
        };
        if since.is_some_and(|since| now.saturating_duration_since(since) >= long) {
            (self.lines, self.other) = (to, None);
        }
    }
}
