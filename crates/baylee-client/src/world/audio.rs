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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    MiraDe,
    MiraEn,
    JunaDe,
    JunaEn,
}

impl Line {
    fn for_cue(cue: &str, german: bool) -> Option<Self> {
        match (cue, german) {
            ("mira.welcome", true) => Some(Self::MiraDe),
            ("mira.welcome", false) => Some(Self::MiraEn),
            ("juna.bridge", true) => Some(Self::JunaDe),
            ("juna.bridge", false) => Some(Self::JunaEn),
            _ => None,
        }
    }

    fn source(self) -> AudioSource {
        let bytes: &[u8] = match self {
            Self::MiraDe => include_bytes!("../../assets/world/audio/mira-de.wav"),
            Self::MiraEn => include_bytes!("../../assets/world/audio/mira-en.wav"),
            Self::JunaDe => include_bytes!("../../assets/world/audio/juna-de.wav"),
            Self::JunaEn => include_bytes!("../../assets/world/audio/juna-en.wav"),
        };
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
