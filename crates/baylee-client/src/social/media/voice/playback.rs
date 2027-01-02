//! A single rodio source over a shared, validated PCM buffer. Seeking starts
//! at the chosen sample without decoding again or waiting on the audio thread,
//! and a changed speed is heard within 15 ms.
use super::{ChatUi, Sheet, SocialHost, codec};
use crate::social::call::state::{Calls, Stage};
use crate::social::media::LineKey;
use baylee_audio::stretch::{self, Stretch};
use bevy::{
    audio::{
        AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, AudioSinkPlayback, ChannelCount,
        Decodable, PlaybackSettings, SampleRate, Source, Volume,
    },
    prelude::*,
};
use std::{
    collections::BTreeSet,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

/// What the player and the audio thread tell each other.
#[derive(Default)]
struct Dial {
    /// The speed's bits.
    speed: AtomicU32,
    /// The sample that is heard.
    at: AtomicU32,
}

#[derive(Asset, TypePath, Clone)]
struct Clip {
    samples: Arc<Vec<i16>>,
    dial: Arc<Dial>,
}

/// The recording on its way out, in the voice's own pitch at every speed.
struct Spoken {
    clip: Clip,
    stretch: Stretch,
    piece: std::array::IntoIter<f32, { stretch::PIECE }>,
}

impl Iterator for Spoken {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(sample) = self.piece.next() {
            return Some(sample);
        }
        let Clip { samples, dial } = &self.clip;
        let speed = f32::from_bits(dial.speed.load(Ordering::Relaxed));
        let at = u32::try_from(self.stretch.at()).unwrap_or(u32::MAX);
        dial.at.store(at, Ordering::Relaxed);
        self.piece = (*self.stretch.next(samples, speed)?).into_iter();
        self.piece.next()
    }
}

impl Source for Spoken {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(codec::RATE).unwrap_or(SampleRate::MIN)
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
impl Decodable for Clip {
    type Decoder = Spoken;
    fn decoder(&self) -> Spoken {
        let at = self.dial.at.load(Ordering::Relaxed);
        Spoken {
            clip: self.clone(),
            stretch: Stretch::new(usize::try_from(at).unwrap_or_default()),
            piece: [0.0; stretch::PIECE].into_iter(),
        }
    }
}

#[derive(Default)]
pub(in crate::social::media) struct Player {
    request: Option<(Option<LineKey>, u8)>,
    pub heard: BTreeSet<LineKey>,
    pub speed: usize,
    serial: u64,
    pub position: u8,
}

impl Player {
    pub fn stop(&mut self) {
        self.request = None;
        self.position = 0;
        self.serial = self.serial.wrapping_add(1);
    }
    pub fn playing(&self, key: Option<&LineKey>) -> bool {
        self.request
            .as_ref()
            .is_some_and(|(k, _)| k.as_ref() == key)
    }
    pub fn play(&mut self, key: Option<LineKey>, bar: Option<u8>) {
        let toggle = bar.is_none() && self.playing(key.as_ref());
        self.stop();
        if !toggle {
            self.request = Some((key, bar.unwrap_or_default().min(47)));
        }
    }
}

#[derive(Component)]
struct Playing {
    serial: u64,
    dial: Arc<Dial>,
    total: u32,
    created: std::time::Instant,
}

fn update(
    mut commands: Commands,
    mut host: ResMut<SocialHost>,
    ui: Res<ChatUi>,
    mut clips: ResMut<Assets<Clip>>,
    mut players: Query<(Entity, &Playing, Option<&mut AudioSink>)>,
) {
    let host = host.bypass_change_detection();
    let files = &mut host.files;
    let volume = Volume::Linear(
        host.machine
            .as_ref()
            .map_or(0.75, |m| f32::from(m.prefs().voice_volume) / 100.),
    );
    let speed = f32::to_bits([1., 1.5, 2.][files.voice.speed]);
    let request = files.voice.request.clone();
    let wanted = request.as_ref().and_then(|(key, bar)| {
        let samples = if let Some(key) = key {
            files.history.get(key)?.samples.as_ref()
        } else {
            files.page.samples.as_ref()
        }?;
        let n = u32::try_from(samples.len()).ok()?;
        Some((samples.clone(), n / 48 * u32::from(*bar), n))
    });
    // A recording is fetched when it is first played.
    let waiting = matches!(&request, Some((Some(key), _))
        if files.reads.contains_key(key)
            || (files.ready && files.once.contains(key) && !files.failed.contains_key(key)));
    if request.is_some()
        && (!ui.shown()
            || (wanted.is_none() && !waiting)
            || matches!(request, Some((None, _))) && ui.sheet != Some(Sheet::Media))
    {
        files.voice.stop();
        files.bump();
    }
    for (entity, source, sink) in &mut players {
        if files.voice.request.is_none() || source.serial != files.voice.serial {
            if let Some(sink) = sink {
                sink.stop();
            }
            commands.entity(entity).try_despawn();
            continue;
        }
        let Some(mut sink) = sink else {
            if source.created.elapsed() > Duration::from_secs(3) {
                files.voice.stop();
                files.bump();
                commands.entity(entity).try_despawn();
            }
            return;
        };
        if sink.empty() {
            files.voice.stop();
            files.bump();
            commands.entity(entity).try_despawn();
            return;
        }
        sink.set_volume(volume);
        source.dial.speed.store(speed, Ordering::Relaxed);
        if let Some((Some(key), _)) = request
            && files.voice.heard.insert(key)
        {
            files.bump();
        }
        let at = u64::from(source.dial.at.load(Ordering::Relaxed));
        let filled = u8::try_from(at * 48 / u64::from(source.total.max(1))).unwrap_or(48);
        files.voice.position = filled;
        return;
    }
    if files.voice.request.is_some()
        && let Some((samples, start, total)) = wanted
    {
        let dial = Arc::new(Dial {
            speed: AtomicU32::new(speed),
            at: AtomicU32::new(start),
        });
        commands.spawn((
            Playing {
                serial: files.voice.serial,
                dial: dial.clone(),
                total,
                created: std::time::Instant::now(),
            },
            AudioPlayer(clips.add(Clip { samples, dial })),
            PlaybackSettings::ONCE.with_volume(volume),
        ));
    }
}

/// The game is silent while a voice is recorded, so none of it gets into the
/// message, and stands back while one is heard. In a call it does too, for the
/// microphone hears it and the friend with it.
fn beside(
    host: Res<SocialHost>,
    calls: Option<Res<Calls>>,
    settings: Option<ResMut<crate::settings::ClientSettings>>,
) {
    let Some(mut settings) = settings else { return };
    let files = &host.files;
    let call = calls.as_ref().and_then(|calls| calls.call.as_ref());
    let talks = call.is_some_and(|call| matches!(call.stage, Stage::Talking | Stage::Mending));
    let left = if files.page.recording.is_some() {
        0.
    } else if files.voice.request.is_some() || files.screening() {
        0.2
    } else if talks {
        0.35
    } else {
        1.
    };
    // Nobody has changed a setting, so nothing is to be saved or drawn.
    settings.bypass_change_detection().audio.beside_a_voice = left;
}

pub(super) fn install(app: &mut App) {
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_audio_source::<Clip>()
            .add_systems(Update, (update, beside).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_click_plays_and_a_new_seek_replaces_the_old_source() {
        let mut player = Player::default();
        assert!(!player.playing(None));
        player.play(None, None);
        assert!(player.playing(None));
        let id = player.serial;
        player.play(None, Some(12));
        assert_ne!(player.serial, id);
        player.play(None, None);
        assert!(!player.playing(None));
    }

    #[test]
    fn a_clip_plays_from_its_place_to_its_end_and_says_where_it_is() {
        let samples: Vec<i16> = (0..4800).collect();
        let dial = Arc::new(Dial {
            speed: AtomicU32::new(1f32.to_bits()),
            at: AtomicU32::new(2400),
        });
        let clip = Clip {
            samples: Arc::new(samples),
            dial: dial.clone(),
        };
        let mut spoken = clip.decoder();
        // A piece of silence comes first, as the audio thread starts.
        let first = spoken.by_ref().nth(stretch::PIECE).expect("sound");
        assert!((first - 2400. / 32_768.).abs() < 1e-5, "{first}");
        assert!(spoken.count() >= 2399);
        assert!(dial.at.load(Ordering::Relaxed) >= 4800);
    }
}
