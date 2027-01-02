//! The sound of a video. It never ends by itself while the video is open, so
//! holding it and going elsewhere are heard within a hundredth of a second and
//! without a click.
use super::{super::worker::reader::Heard, Heard as Time};
use crate::social::media::SocialHost;
use bevy::{
    audio::{
        AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, AudioSinkPlayback, ChannelCount,
        Decodable, PlaybackSettings, SampleRate, Source, Volume,
    },
    prelude::*,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    time::Duration,
};

/// Samples of a channel in a millisecond.
const MS: u32 = 48;
/// Samples of a channel that are given at once: ten milliseconds.
const PIECE: u32 = 480;
/// No place to go to.
const NOWHERE: u32 = u32::MAX;
/// From here to the ear: what the device holds ready, on average.
const LATE: f64 = 25.;
/// As long as this a device takes to start.
const SLOW: Duration = Duration::from_millis(700);

/// What the player and the audio thread tell each other.
pub(super) struct Dial {
    run: AtomicBool,
    over: AtomicBool,
    /// The sample to go on from.
    jump: AtomicU32,
    /// The sample that is on its way out.
    at: AtomicU32,
    /// Pieces that were taken.
    taken: AtomicU32,
}

impl Default for Dial {
    fn default() -> Self {
        Self {
            run: AtomicBool::new(false),
            over: AtomicBool::new(false),
            jump: AtomicU32::new(NOWHERE),
            at: AtomicU32::new(0),
            taken: AtomicU32::new(0),
        }
    }
}

impl Dial {
    pub fn run(&self, on: bool) {
        self.run.store(on, Relaxed);
    }

    pub fn jump(&self, ms: u32) {
        self.jump.store(ms.saturating_mul(MS), Relaxed);
    }

    pub fn leave(&self) {
        self.over.store(true, Relaxed);
    }

    /// What is heard now, `since` it was given to the device.
    pub fn heard(&self, since: Duration) -> Time {
        let jump = self.jump.load(Relaxed);
        if self.taken.load(Relaxed) == 0 {
            return if since < SLOW {
                Time::Soon
            } else {
                Time::Never
            };
        }
        let at = if jump == NOWHERE {
            self.at.load(Relaxed)
        } else {
            jump
        };
        Time::At(f64::from(at) / f64::from(MS) - LATE)
    }
}

#[derive(Asset, TypePath, Clone)]
struct Track {
    heard: Arc<Heard>,
    dial: Arc<Dial>,
}

impl Track {
    fn channels(&self) -> u32 {
        u32::from(self.heard.channels.clamp(1, 2))
    }

    /// Samples of one channel.
    fn len(&self) -> u32 {
        u32::try_from(self.heard.samples.len()).unwrap_or(u32::MAX) / self.channels()
    }

    fn sample(&self, at: u32, channel: u32) -> f32 {
        let at = at as usize * self.channels() as usize + channel as usize;
        self.heard
            .samples
            .get(at)
            .map_or(0., |sample| f32::from(*sample) / 32_768.)
    }
}

/// The sound on its way out.
struct Running {
    track: Track,
    /// The next sample of a channel.
    at: u32,
    /// How loud the last one was.
    loud: f32,
    piece: Vec<f32>,
    next: usize,
}

impl Running {
    /// Ten more milliseconds: of the video, of silence, or from one to the
    /// other.
    fn refill(&mut self) -> Option<()> {
        let dial = self.track.dial.clone();
        if dial.over.load(Relaxed) {
            return None;
        }
        dial.taken.fetch_add(1, Relaxed);
        let before = self.at;
        let jump = dial.jump.swap(NOWHERE, Relaxed);
        if jump != NOWHERE {
            self.at = jump.min(self.track.len());
        }
        let run = dial.run.load(Relaxed);
        dial.at.store(self.at, Relaxed);
        let to = if run { 1. } else { 0. };
        let channels = self.track.channels();
        self.piece.clear();
        self.next = 0;
        for n in 0..PIECE {
            let share = n as f32 / PIECE as f32;
            let loud = self.loud + (to - self.loud) * share;
            for channel in 0..channels {
                let mut sample = self.track.sample(self.at.saturating_add(n), channel);
                if jump == NOWHERE {
                    sample *= loud;
                } else {
                    // What was heard last goes as the other comes.
                    let old = self.track.sample(before.saturating_add(n), channel);
                    sample = old * self.loud * (1. - share) + sample * to * share;
                }
                self.piece.push(sample);
            }
        }
        if run || self.loud > 0. {
            self.at = self.at.saturating_add(PIECE).min(self.track.len());
        }
        self.loud = to;
        Some(())
    }
}

impl Iterator for Running {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.next >= self.piece.len() {
            self.refill()?;
        }
        let sample = self.piece.get(self.next).copied();
        self.next += 1;
        sample
    }
}

impl Source for Running {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(u16::from(self.track.heard.channels)).unwrap_or(ChannelCount::MIN)
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(MS * 1000).unwrap_or(SampleRate::MIN)
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Decodable for Track {
    type Decoder = Running;
    fn decoder(&self) -> Running {
        Running {
            track: self.clone(),
            at: 0,
            loud: 0.,
            piece: Vec::with_capacity(2 * PIECE as usize),
            next: 0,
        }
    }
}

/// The player behind a video's sound.
#[derive(Component)]
pub(super) struct Sounding(Arc<Dial>);

/// Gives a sound to the device. It stays silent until its dial runs.
pub(super) fn start(heard: Arc<Heard>, dial: Arc<Dial>) -> impl Command {
    move |world: &mut World| {
        let Some(mut tracks) = world.get_resource_mut::<Assets<Track>>() else {
            return;
        };
        let track = tracks.add(Track {
            heard,
            dial: dial.clone(),
        });
        world.spawn((
            Sounding(dial),
            AudioPlayer(track),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(0.)),
        ));
    }
}

/// As loud as the player wants it, and gone with its video.
fn follow(
    mut c: Commands,
    host: Res<SocialHost>,
    mut players: Query<(Entity, &Sounding, Option<&mut AudioSink>)>,
) {
    let loud = host
        .machine()
        .map_or(0.75, |m| f32::from(m.prefs().voice_volume) / 100.);
    let loud = if host.files.muted { 0. } else { loud };
    for (entity, sounding, sink) in &mut players {
        if sounding.0.over.load(Relaxed) {
            if let Some(sink) = sink {
                sink.stop();
            }
            c.entity(entity).try_despawn();
        } else if let Some(mut sink) = sink
            && (sink.volume().to_linear() - loud).abs() > f32::EPSILON
        {
            sink.set_volume(Volume::Linear(loud));
        }
    }
}

pub(super) fn install(app: &mut App) {
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_audio_source::<Track>().add_systems(Update, follow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second of two channels, the right one the left one turned over.
    fn running() -> (Running, Arc<Dial>) {
        let dial = Arc::<Dial>::default();
        let samples = (0..48_000).flat_map(|n: i32| {
            let s = (n % 30_000) as i16;
            [s, -s]
        });
        let heard = Arc::new(Heard {
            channels: 2,
            samples: samples.collect(),
        });
        let track = Track {
            heard,
            dial: dial.clone(),
        };
        (track.decoder(), dial)
    }

    fn piece(running: &mut Running) -> Vec<f32> {
        running.by_ref().take(2 * PIECE as usize).collect()
    }

    #[test]
    fn it_holds_goes_on_and_ends_with_its_video() {
        let (mut running, dial) = running();
        assert!(matches!(dial.heard(Duration::ZERO), Time::Soon));
        assert!(matches!(dial.heard(SLOW), Time::Never));
        assert!(piece(&mut running).iter().all(|s| *s == 0.));
        assert_eq!(dial.at.load(Relaxed), 0);

        dial.run(true);
        piece(&mut running);
        let heard = piece(&mut running);
        let value = |n: u32| n as f32 / 32_768.;
        assert!((heard[0] - value(480)).abs() < 1e-6 && (heard[1] + heard[0]).abs() < 1e-6);
        assert_eq!(dial.at.load(Relaxed), 480);

        // Held, the last piece fades and the place stays.
        dial.run(false);
        let faded = piece(&mut running);
        assert!(faded[0] > 0. && faded[958].abs() < value(5));
        assert!(piece(&mut running).iter().all(|s| *s == 0.));
        assert!(piece(&mut running).iter().all(|s| *s == 0.));
        assert_eq!(dial.at.load(Relaxed), 1440);

        dial.leave();
        assert_eq!(running.by_ref().next(), None);
    }

    #[test]
    fn a_jump_fades_from_one_place_to_the_other() {
        let (mut running, dial) = running();
        dial.run(true);
        piece(&mut running);
        dial.jump(500);
        // Its new place is known before the audio thread has been there.
        assert_eq!(dial.heard(Duration::ZERO), Time::At(500. - LATE));
        let across = piece(&mut running);
        let value = |n: u32| n as f32 / 32_768.;
        assert!((across[0] - value(480)).abs() < 1e-6);
        assert!((across[958] - value(24_479)).abs() < 0.01);
        assert!(across.chunks(2).map(|c| c[0]).is_sorted());
        assert!((piece(&mut running)[0] - value(24_480)).abs() < 1e-6);

        // Behind the end there is silence, and no end.
        dial.jump(1000);
        piece(&mut running);
        assert!(piece(&mut running).iter().all(|s| *s == 0.));
        assert_eq!(dial.at.load(Relaxed), 48_000);
    }
}
