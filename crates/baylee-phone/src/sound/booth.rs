//! Carries the sound between the devices and the call, 10 ms at a time.
//!
//! The microphone sets the pace of what is said and the loudspeaker that of
//! what is heard. Where one of them is missing, or stands still, the
//! machine's clock takes its place, for the other side must never think that
//! the line broke because somebody has no microphone.

#![expect(
    clippy::cast_precision_loss,
    reason = "counts of samples, hours of them at most"
)]

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use baylee_audio::resample::Resampler;
use baylee_call::talk::Talk;
use baylee_call::voice::{RATE, STEP};

use super::clock::Clock;
use super::{Devices, Heard, Played};

/// One step.
const TICK: Duration = Duration::from_millis(10);
/// A microphone that gave nothing for so long is replaced by silence.
const STALLS: Duration = Duration::from_millis(60);
/// What the microphone may be behind before some of it is left out.
const BEHIND: f64 = 0.08;
/// What waits for the loudspeaker beyond the block it takes at once: to begin
/// with, at least and at most, in seconds.
const SPARE: (f64, f64, f64) = (0.010, 0.004, 0.080);
/// What should be left of it at the worst moment, in seconds.
const LEFT: f64 = 0.006;
/// The worst moment is that of the last two minutes, which are remembered in
/// pieces. A machine that is late now and then is so again.
const PIECE: Duration = Duration::from_secs(5);
const PIECES: usize = 24;
/// What the echo lies behind the newest there is, beside a block, in seconds.
const SAFE: f64 = 0.005;
/// The echo's speed may leave the measured one by this much to catch up.
const PULL: f64 = 300e-6;
/// And would do so within this many seconds.
const WITHIN: f64 = 4.0;
/// Further off than this it jumps, in seconds.
const JUMP: f64 = 0.02;
/// A microphone that gives nothing but zeros for so long is switched off
/// somewhere, in steps.
const DEAD: u32 = 200;

/// The microphone's side.
struct In {
    from: Arc<Heard>,
    to_ours: Option<Resampler>,
    clock: Clock,
    /// Our rate, and not yet said.
    waits: VecDeque<f32>,
    zeros: u32,
}

/// The loudspeaker's side.
struct Out {
    to: Arc<Played>,
    from_ours: Option<Resampler>,
    clock: Clock,
    reserve: Reserve,
    /// What it played, on its way to the echo filter.
    echo: Resampler,
    waits: VecDeque<f32>,
    /// Whether it goes along with the microphone.
    along: bool,
    /// Samples that were given out as silence before they were there.
    owed: usize,
}

/// How the devices do.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    /// The own voice, from 0 to 1.
    pub own: f32,
    /// The other side's.
    pub theirs: f32,
    /// There is no microphone.
    pub no_heard: bool,
    /// There is one, and it gives nothing at all.
    pub dead: bool,
    /// There is no loudspeaker.
    pub no_played: bool,
    /// How often the loudspeaker ran dry.
    pub dry: u32,
    /// Milliseconds that wait for the loudspeaker.
    pub waits: u32,
}

/// Both sides.
#[derive(Default)]
pub(crate) struct Booth {
    heard: Option<In>,
    played: Option<Out>,
    said: Option<Instant>,
    gave: Option<Instant>,
    spoken: Vec<f32>,
    pub(crate) level: Level,
}

impl Booth {
    /// These are the devices from now on.
    pub(crate) fn set(&mut self, devices: Devices) {
        self.heard = devices.heard.map(|from| In {
            to_ours: (from.rate != RATE).then(|| Resampler::new(from.rate, RATE)),
            clock: Clock::new(from.rate),
            waits: VecDeque::new(),
            zeros: 0,
            from,
        });
        self.played = devices.played.map(|to| Out {
            from_ours: (to.rate != RATE).then(|| Resampler::new(RATE, to.rate)),
            clock: Clock::new(to.rate),
            reserve: Reserve::default(),
            echo: Resampler::new(to.rate, RATE),
            waits: VecDeque::new(),
            along: false,
            owed: 0,
            to,
        });
        self.level.no_heard = self.heard.is_none();
        self.level.no_played = self.played.is_none();
        self.level.dead = false;
    }

    /// The call is over.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// Does what is due, and says when to come again.
    pub(crate) fn work(&mut self, talk: &mut Talk, now: Instant) -> Instant {
        self.hear(talk, now);
        self.play(talk, now);
        // The devices wake nobody, so their next block is waited for.
        let heard = self.heard.as_ref().map_or(TICK, |heard| {
            let missing = STEP.saturating_sub(heard.waits.len()) as f64;
            Duration::from_secs_f64(missing / f64::from(RATE))
        });
        now + heard.clamp(Duration::from_millis(2), Duration::from_millis(6))
    }

    fn hear(&mut self, talk: &mut Talk, now: Instant) {
        let mut said = *self.said.get_or_insert(now);
        // Until when the microphone is waited for.
        let mut wait = TICK;
        if let Some(heard) = &mut self.heard {
            heard.fetch();
            while heard.waits.len() >= STEP {
                let mut step = [0.0; STEP];
                for (to, from) in step.iter_mut().zip(heard.waits.drain(..STEP)) {
                    *to = from;
                }
                let silent = step.iter().all(|sample| *sample == 0.0);
                heard.zeros = if silent {
                    heard.zeros.saturating_add(1)
                } else {
                    0
                };
                self.level.dead = heard.zeros >= DEAD;
                let mut echo = [0.0; STEP];
                if let Some(played) = &mut self.played {
                    played.echo(heard, &mut echo);
                }
                talk.say(now, &mut step, &echo);
                self.level.own = meter(self.level.own, &step);
                said = now;
            }
            wait = STALLS;
        }
        if now.saturating_duration_since(said) > STALLS * 4 {
            said = now.checked_sub(wait).unwrap_or(now);
        }
        while now.saturating_duration_since(said) >= wait {
            talk.say(now, &mut [0.0; STEP], &[0.0; STEP]);
            self.level.own = meter(self.level.own, &[0.0; STEP]);
            said += TICK;
        }
        self.said = Some(said);
    }

    fn play(&mut self, talk: &mut Talk, now: Instant) {
        let mut step = [0.0; STEP];
        if let Some(played) = &mut self.played {
            played.clock.look(&played.to.stamp);
            // While nobody listens the echo's tape must not fill up.
            let most = played.to.rate as usize / 4;
            let old = played.to.echo.len().saturating_sub(most);
            played.to.echo.skip(old);
            let want = played.want(now, &mut self.level);
            // A device that never asks would fill up.
            while played.to.tape.len() < want {
                talk.give(&mut step);
                self.level.theirs = meter(self.level.theirs, &step);
                match &mut played.from_ours {
                    None => {
                        played.to.tape.push(step);
                    }
                    Some(from) => {
                        self.spoken.clear();
                        from.run(&step, &mut self.spoken);
                        played.to.tape.push(self.spoken.iter().copied());
                    }
                }
            }
            self.level.waits = (played.to.tape.len() * 1000 / played.to.rate as usize) as u32;
            return;
        }
        let gave = self.gave.get_or_insert(now);
        while now.saturating_duration_since(*gave) >= TICK {
            talk.give(&mut step);
            self.level.theirs = meter(self.level.theirs, &step);
            *gave += TICK;
            if now.saturating_duration_since(*gave) > STALLS * 4 {
                *gave = now;
            }
        }
    }
}

impl In {
    /// Takes what the device gave.
    fn fetch(&mut self) {
        self.clock.look(&self.from.stamp);
        let behind = (BEHIND * f64::from(self.from.rate)) as usize;
        let waits = self.from.tape.len();
        if waits > behind {
            // The thread stood still. Old words would stay old for good.
            self.from.tape.skip(waits - behind / 4);
        }
        match &mut self.to_ours {
            None => {
                let waits = &mut self.waits;
                self.from
                    .tape
                    .pull(usize::MAX, |sample| waits.push_back(sample));
            }
            Some(to_ours) => {
                let mut theirs = Vec::new();
                self.from
                    .tape
                    .pull(usize::MAX, |sample| theirs.push(sample));
                let mut ours = Vec::new();
                to_ours.run(&theirs, &mut ours);
                self.waits.extend(ours);
            }
        }
    }

    /// When the next sample that is said was heard, by the machine's clock.
    fn when(&self) -> f64 {
        let waits = self.waits.len() as f64 * f64::from(self.from.rate) / f64::from(RATE);
        self.clock.when(self.from.tape.taken() as f64 - waits)
    }
}

/// What waits for the loudspeaker beyond its block, learned from how near it
/// came to running dry. Running dry is heard, and a few hundredths of a second
/// more on the way are not. So it grows at once by what was missing, and
/// shrinks only after minutes in which less would have done.
struct Reserve {
    /// In seconds.
    spare: f64,
    begun: bool,
    /// It runs dry right now.
    dry: bool,
    /// When this piece began, and the least that was left in it.
    piece: Option<Instant>,
    least: f64,
    /// The least of the pieces before.
    before: VecDeque<f64>,
}

impl Default for Reserve {
    fn default() -> Self {
        Self {
            spare: SPARE.0,
            begun: false,
            dry: false,
            piece: None,
            least: f64::INFINITY,
            before: VecDeque::new(),
        }
    }
}

impl Reserve {
    /// At the worst moment since the last look `left` seconds were left over,
    /// and `short` seconds were missing. Whether it has begun to run dry.
    fn look(&mut self, now: Instant, left: f64, short: f64) -> bool {
        if !self.begun {
            return false;
        }
        if short > 0.0 {
            let begins = !std::mem::replace(&mut self.dry, true);
            let more = short + if begins { LEFT } else { 0.0 };
            self.spare = (self.spare + more).min(SPARE.2);
            (self.piece, self.least) = (Some(now), f64::INFINITY);
            self.before.clear();
            return begins;
        }
        self.dry = false;
        self.least = self.least.min(left);
        if now.saturating_duration_since(*self.piece.get_or_insert(now)) < PIECE {
            return false;
        }
        self.before.push_back(self.least);
        (self.piece, self.least) = (Some(now), f64::INFINITY);
        if self.before.len() >= PIECES {
            let worst = self.before.iter().copied().fold(f64::INFINITY, f64::min);
            let less = ((worst - LEFT) / 2.0).clamp(0.0, self.spare - SPARE.1);
            self.spare -= less;
            self.before.pop_front();
            self.before.iter_mut().for_each(|left| *left -= less);
        }
        false
    }
}

impl Out {
    /// How many samples should wait for the device.
    fn want(&mut self, now: Instant, level: &mut Level) -> usize {
        let rate = f64::from(self.to.rate);
        let block = self.to.block.load(Ordering::Relaxed);
        let left = self.to.left.swap(u32::MAX, Ordering::Relaxed);
        let short = self.to.short.swap(0, Ordering::Relaxed);
        // What it takes before the first words is no sign of anything.
        self.reserve.begun |= level.theirs > 0.0;
        let (left, short) = (f64::from(left) / rate, f64::from(short) / rate);
        level.dry += u32::from(self.reserve.look(now, left, short));
        block as usize + (self.reserve.spare * rate) as usize
    }

    /// What the loudspeaker played when the microphone heard the step that is
    /// said next.
    fn echo(&mut self, heard: &In, out: &mut [f32; STEP]) {
        if !self.clock.runs() || !heard.clock.runs() {
            return;
        }
        let rate = f64::from(self.to.rate);
        let block = f64::from(self.to.block.load(Ordering::Relaxed));
        // The step was taken off `waits` already, so this is its end.
        let should = self.clock.at(heard.when()) - block - SAFE * rate;
        let step = STEP as f64 * rate / f64::from(RATE);
        let waits = self.waits.len() as f64 * rate / f64::from(RATE);
        let is = (self.to.echo.taken() + self.owed) as f64 - waits + step;
        let off = should - is;
        if !self.along || off.abs() > JUMP * rate {
            // The beginning, or one of the devices stood still.
            self.waits.clear();
            self.owed = 0;
            let skip = should - step - self.to.echo.taken() as f64;
            self.along = skip >= 0.0 && skip <= self.to.echo.len() as f64;
            self.to.echo.skip(skip.max(0.0) as usize);
            if !self.along {
                return;
            }
        }
        let off = if off.abs() > JUMP * rate { 0.0 } else { off };
        let pull = (off / (WITHIN * rate)).clamp(-PULL, PULL);
        let speed =
            (self.clock.speed() / rate) / (heard.clock.speed() / f64::from(heard.from.rate));
        self.echo.set_speed(speed + pull);
        while self.waits.len() < STEP {
            self.owed -= self.to.echo.skip(self.owed);
            // Small pieces, so as not to reach for what is yet to be played.
            let want = (rate / 1000.0) as usize;
            let mut theirs = Vec::with_capacity(want);
            let some = self.to.echo.pull(want, |sample| theirs.push(sample));
            theirs.resize(want, 0.0);
            self.owed += want - some;
            let mut ours = Vec::with_capacity(STEP);
            self.echo.run(&theirs, &mut ours);
            self.waits.extend(ours);
        }
        for (to, from) in out.iter_mut().zip(self.waits.drain(..STEP)) {
            *to = from;
        }
    }
}

/// How loud a step is, from 0 to 1 over 50 dB, falling slowly.
fn meter(before: f32, step: &[f32; STEP]) -> f32 {
    let power = step.iter().map(|sample| sample * sample).sum::<f32>() / STEP as f32;
    let loud = ((10.0 * (power + 1e-12).log10() + 55.0) / 50.0).clamp(0.0, 1.0);
    loud.max(before - 0.03)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A call thread that is late now and then, for `minutes`, and how often
    /// the loudspeaker ran dry in each. A device takes 10 ms at once.
    fn late(minutes: usize, by: impl Fn(u64) -> f64) -> (Vec<u32>, f64) {
        let mut reserve = Reserve {
            begun: true,
            ..Reserve::default()
        };
        let began = Instant::now();
        let mut dry = vec![0; minutes];
        for step in 0..minutes as u64 * 6_000 {
            let now = began + step as u32 * TICK;
            let over = reserve.spare - by(step);
            let begins = reserve.look(now, over.max(0.0), (-over).max(0.0));
            dry[(step / 6_000) as usize] += u32::from(begins);
        }
        (dry, reserve.spare)
    }

    #[test]
    fn a_machine_that_is_late_now_and_then_is_heard_once() {
        // 30 ms late every 20 seconds, and never more than 1 ms otherwise.
        let (dry, spare) = late(30, |step| if step % 2_000 == 1_500 { 0.03 } else { 0.001 });
        assert_eq!((dry[0], dry[1..].iter().sum::<u32>()), (1, 0), "{dry:?}");
        assert!((0.03..0.05).contains(&spare), "{spare}");
    }

    #[test]
    fn a_machine_that_is_on_time_waits_for_nothing() {
        let (dry, spare) = late(10, |_| 0.0005);
        assert_eq!(dry.iter().sum::<u32>(), 0);
        assert!(spare < 0.008, "{spare}");
        // One bad moment is forgotten again, but not at once.
        let (_, soon) = late(3, |step| if step == 6_100 { 0.05 } else { 0.0005 });
        let (_, later) = late(12, |step| if step == 6_100 { 0.05 } else { 0.0005 });
        assert!(soon > 0.05 && later < 0.012, "{soon} {later}");
    }

    #[test]
    fn a_machine_that_stands_still_does_not_wait_for_ever() {
        let (_, spare) = late(1, |step| if step % 500 == 0 { 0.4 } else { 0.0 });
        assert!(spare <= SPARE.2, "{spare}");
    }

    /// What is played tells its own time, so that the echo can be asked when
    /// it was played.
    fn tells(time: f64) -> f32 {
        (time % 8.0 / 8.0) as f32
    }

    /// Two devices with these rates, off by so many millionths, in blocks of
    /// so many samples. Gives how much later than the microphone's step its
    /// echo was played, in samples of ours, for each step.
    fn run(out: (u32, f64, usize), heard: (u32, f64, usize), seconds: f64) -> Vec<(f64, f64)> {
        let began = Instant::now();
        let (from, to) = (
            Arc::new(Heard::new(heard.0, began)),
            Arc::new(Played::new(out.0, began)),
        );
        let mut booth = Booth::default();
        booth.set(Devices {
            heard: Some(from.clone()),
            played: Some(to.clone()),
        });
        let true_out = f64::from(out.0) * (1.0 + out.1 / 1e6);
        let true_in = f64::from(heard.0) * (1.0 + heard.1 / 1e6);
        let (mut gave, mut took) = (0usize, 0usize);
        let mut found = Vec::new();
        let mut now = 0.0;
        while now < seconds {
            now += 0.005;
            // The devices' own threads are a little late, never early.
            let late = |count: usize| (count * 7919 % 900) as f64 / 1e6;
            while (gave + out.2) as f64 / true_out + late(gave) < now {
                let sound = (gave..gave + out.2).map(|at| tells(at as f64 / true_out));
                to.tape.push(sound);
                let at = (gave + out.2) as f64 / true_out + late(gave);
                to.give_at(out.2, |_| (), Duration::from_secs_f64(at));
                gave += out.2;
            }
            while (took + heard.2) as f64 / true_in + late(took) < now {
                let sound = (took..took + heard.2).map(|at| tells(at as f64 / true_in));
                let at = (took + heard.2) as f64 / true_in + late(took);
                from.take_at(sound, Duration::from_secs_f64(at));
                took += heard.2;
            }
            let Booth {
                heard: Some(heard),
                played: Some(played),
                ..
            } = &mut booth
            else {
                unreachable!()
            };
            heard.fetch();
            played.clock.look(&played.to.stamp);
            while heard.waits.len() >= STEP {
                let step: Vec<f32> = heard.waits.drain(..STEP).collect();
                let mut echo = [0.0; STEP];
                played.echo(heard, &mut echo);
                let off = (f64::from(step[200]) - f64::from(echo[200])) * 8.0;
                // Around its jumps the made-up sound tells no time.
                let clear = (0.1..7.9).contains(&(now % 8.0));
                if clear && off.abs() < 1.0 && echo.iter().all(|sample| *sample != 0.0) {
                    found.push((now, off * f64::from(RATE)));
                }
            }
        }
        found
    }

    #[test]
    fn the_echo_keeps_its_place_though_the_devices_drift() {
        for (out, heard) in [
            ((48_000, 0.0, 480), (48_000, 0.0, 480)),
            ((48_000, 90.0, 512), (48_000, -60.0, 512)),
            ((44_100, -120.0, 441), (48_000, 30.0, 480)),
            ((48_000, 20.0, 1024), (16_000, -45.0, 160)),
        ] {
            let found = run(out, heard, 150.0);
            assert!(found.len() > 14_000, "{out:?} {heard:?}: {}", found.len());
            let settled: Vec<f64> = found
                .iter()
                .filter(|(time, _)| *time > 30.0)
                .map(|(_, off)| *off)
                .collect();
            let least = settled.iter().copied().fold(f64::INFINITY, f64::min);
            let most = settled.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            // Never later than what the microphone hears, and steady.
            assert!(least > 0.0, "{out:?} {heard:?}: {least}");
            assert!(most < 0.03 * f64::from(RATE), "{out:?} {heard:?}: {most}");
            assert!(most - least < 3.0, "{out:?} {heard:?}: {least} to {most}");
            let steps = settled.windows(100).map(|some| (some[99] - some[0]).abs());
            let worst = steps.fold(0.0, f64::max);
            assert!(
                worst < 2.0,
                "{out:?} {heard:?}: {worst} samples in a second"
            );
        }
    }
}
