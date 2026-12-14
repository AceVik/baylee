//! Adventure speaks only on a server-approved conversation. A server cue
//! selects a bundled line and never becomes a path or a network request.
use crate::{music::AdventureMix, prefs::Prefs, settings::ClientSettings};
use baylee_client_core::{
    audiomix::{AudioMix, Channel},
    cue::Loudness,
};
use baylee_client_world_ui::ToggleMusic;
use baylee_world_client_core::{Phase, WorldClient};
use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume},
    prelude::*,
    window::PrimaryWindow,
};
use std::collections::BTreeMap;

pub(super) fn install(app: &mut App) {
    app.init_resource::<AdventureMix>()
        // After the HUD has handled presses and closed any old dialogue.
        .add_systems(PostUpdate, (music_switch, listen.pipe(play)).chain());
}

fn music_switch(mut presses: MessageReader<ToggleMusic>, settings: Option<ResMut<ClientSettings>>) {
    if presses.read().count() % 2 == 1
        && let Some(mut settings) = settings
    {
        settings.music.toggle();
        settings.save();
    }
}

/// The client knows only cue keys, not which NPCs can use them.
struct Recording {
    cue: &'static str,
    de: &'static [u8],
    en: &'static [u8],
}

macro_rules! recording {
    ($cue:literal, $file:literal) => {
        Recording {
            cue: $cue,
            de: include_bytes!(concat!("../../assets/world/audio/", $file, "-de.wav")),
            en: include_bytes!(concat!("../../assets/world/audio/", $file, "-en.wav")),
        }
    };
}

const RECORDINGS: &[Recording] = &[
    recording!("mira.welcome", "mira"),
    recording!("juna.bridge", "juna"),
    recording!("fen.dew", "fen"),
    recording!("sol.charms", "sol"),
    recording!("arel.bells", "arel"),
    recording!("lio.stalls", "lio"),
    recording!("scout.challenge", "scout"),
    recording!("thorn.paths", "thorn"),
    recording!("ash.ember", "ash"),
    recording!("neri.clearing", "neri"),
    recording!("nela.sail", "nela"),
    recording!("bork.verse", "bork"),
    recording!("jan.boots", "jan"),
    recording!("tavi.gear", "tavi"),
    recording!("ida.cake", "ida"),
    recording!("sela.whistle", "sela"),
    recording!("jori.home", "jori"),
    recording!("kuno.charm", "kuno"),
    recording!("echo.moss", "echo"),
    recording!("oda.foundry", "oda"),
    recording!("soot.forge", "soot"),
    recording!("glass.crack", "glass"),
    recording!("cantor.choir", "cantor"),
    recording!("bell.fourth", "bell"),
    recording!("pim.sail", "pim"),
    recording!("veitlin.hall", "veitlin"),
    recording!("varo.stone", "varo"),
    recording!("niss.scarf", "niss"),
    recording!("brum.bees", "brum"),
    recording!("jasp.boots", "jasp"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Line {
    recording: usize,
    german: bool,
}

impl Line {
    fn for_cue(cue: &str, german: bool) -> Option<Self> {
        let recording = RECORDINGS.iter().position(|pair| pair.cue == cue)?;
        Some(Self { recording, german })
    }

    fn source(self) -> AudioSource {
        let pair = &RECORDINGS[self.recording];
        let bytes = if self.german { pair.de } else { pair.en };
        AudioSource {
            bytes: bytes.into(),
        }
    }
}

/// Keep the serial even after the playback entity expires. A later projection
/// of the same conversation must never restart the line.
#[derive(Default, Clone, Copy)]
struct Request {
    exploring: bool,
    line: Option<(u64, Line)>,
    gain: f32,
    dip: f32,
}

fn listen(
    world: Option<Res<WorldClient>>,
    settings: Option<Res<ClientSettings>>,
    prefs: Option<Res<Prefs>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) -> Request {
    let mut request = Request::default();
    let Some(world) = world.filter(|w| !w.exit) else {
        return request;
    };
    request.exploring = matches!(world.phase, Phase::Editor | Phase::Exploring);
    let Some(id) = world.dialogue.filter(|_| world.phase == Phase::Exploring) else {
        return request;
    };
    let Some(line) = world
        .view
        .as_ref()
        .filter(|v| !v.battling && !v.paused)
        .and_then(|v| v.npcs.iter().find(|npc| npc.id == id))
        .and_then(|npc| npc.voice.as_deref())
        .and_then(|cue| Line::for_cue(cue, world.german))
    else {
        return request;
    };
    let mix = settings.map_or_else(AudioMix::default, |s| s.audio);
    let account = prefs.map_or_else(Loudness::default, |p| p.all().sound);
    request.line = Some((world.conversation, line));
    request.gain =
        account.gain() * mix.channel_gain(Channel::Interface, crate::quality::focused(&windows));
    if mix.lower_music && request.gain > 0.0 {
        request.dip = account.gain() * mix.effects() * mix.channel(Channel::Interface);
    }
    request
}

#[derive(Component)]
struct Speaker;

fn play(
    In(request): In<Request>,
    mut commands: Commands,
    mut mix: ResMut<AdventureMix>,
    sources: Option<ResMut<Assets<AudioSource>>>,
    mut playing: Query<(Entity, Option<&mut AudioSink>), With<Speaker>>,
    mut bank: Local<BTreeMap<Line, Handle<AudioSource>>>,
    mut last: Local<Option<(u64, Line)>>,
) {
    let mut speech = 0.0;
    let changed = *last != request.line;
    *last = request.line;
    for (entity, sink) in &mut playing {
        if changed {
            if let Some(sink) = sink {
                sink.stop();
            }
            commands.entity(entity).try_despawn();
        } else if let Some(mut sink) = sink {
            if (sink.volume().to_linear() - request.gain).abs() > f32::EPSILON {
                sink.set_volume(Volume::Linear(request.gain));
            }
            speech = request.dip;
        }
    }
    mix.set_if_neq(AdventureMix {
        active: request.exploring,
        speech,
    });
    if changed
        && request.gain > 0.0
        && let Some((_, line)) = request.line
        && let Some(mut sources) = sources
    {
        let handle = bank
            .entry(line)
            .or_insert_with(|| sources.add(line.source()));
        commands.spawn((
            Speaker,
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(request.gain)),
        ));
    }
}

#[cfg(test)]
mod tests;
