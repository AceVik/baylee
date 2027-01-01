//! A single rodio source over a shared, validated PCM buffer. Seeking starts
//! at the chosen sample without decoding again or waiting on the audio thread.
use super::{ChatUi, Sheet, SocialHost, codec};
use crate::social::media::LineKey;
use bevy::{
    audio::{
        AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, AudioSinkPlayback, ChannelCount,
        Decodable, PlaybackSettings, SampleRate, Source, Volume,
    },
    prelude::*,
};
use std::{collections::BTreeSet, sync::Arc, time::Duration};

#[derive(Asset, TypePath, Clone)]
struct Clip {
    samples: Arc<Vec<i16>>,
    at: usize,
}

impl Iterator for Clip {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let value = self.samples.get(self.at)?;
        self.at += 1;
        Some(f32::from(*value) / 32768.)
    }
}

impl Source for Clip {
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
        let n = u64::try_from(self.samples.len().saturating_sub(self.at)).ok()?;
        Some(Duration::from_nanos(
            n * 1_000_000_000 / u64::from(codec::RATE),
        ))
    }
}
impl Decodable for Clip {
    type Decoder = Self;
    fn decoder(&self) -> Self {
        self.clone()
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
    start: u32,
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
    let speed = [1., 1.5, 2.][files.voice.speed];
    let request = files.voice.request.clone();
    let wanted = request.as_ref().and_then(|(key, bar)| {
        let samples = if let Some(key) = key {
            files.history.get(key)?.samples.as_ref()
        } else {
            files.page.samples.as_ref()
        }?;
        let n = u32::try_from(samples.len()).ok()?;
        Some((samples.clone(), n * u32::from(*bar) / 48, n))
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
        sink.set_speed(speed);
        if let Some((Some(key), _)) = request
            && files.voice.heard.insert(key)
        {
            files.bump();
        }
        let pos = u32::try_from(sink.position().as_millis()).unwrap_or_default();
        let samples = source.start.saturating_add(pos.saturating_mul(24));
        let filled = u8::try_from(samples.saturating_mul(48) / source.total.max(1)).unwrap_or(48);
        files.voice.position = filled;
        return;
    }
    if files.voice.request.is_some()
        && let Some((samples, start, total)) = wanted
    {
        commands.spawn((
            Playing {
                serial: files.voice.serial,
                start,
                total,
                created: std::time::Instant::now(),
            },
            AudioPlayer(clips.add(Clip {
                samples,
                at: usize::try_from(start).unwrap_or_default(),
            })),
            PlaybackSettings::ONCE.with_speed(speed).with_volume(volume),
        ));
    }
}

pub(super) fn install(app: &mut App) {
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_audio_source::<Clip>().add_systems(Update, update);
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
        let clip = Clip {
            samples: Arc::new(vec![100, 200, i16::MIN]),
            at: 2,
        };
        assert_eq!(clip.decoder().collect::<Vec<_>>(), [-1.]);
    }
}
