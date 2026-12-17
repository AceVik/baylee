//! Adventure speaks only on a server-approved conversation. The score,
//! environmental loops and both languages of every line are bundled locally.
mod ambience;

use crate::{music::AdventureMix, prefs::Prefs, settings::ClientSettings};
use baylee_client_core::{
    audiomix::{AudioMix, Channel},
    cue::Loudness,
    music::Place,
};
use baylee_client_world_ui::ToggleMusic;
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Npc, Snapshot, Zone};
use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume},
    prelude::*,
    window::PrimaryWindow,
};
use std::collections::BTreeSet;
use uuid::Uuid;

pub(super) fn install(app: &mut App) {
    app.init_resource::<AdventureMix>()
        // After the HUD has handled presses and closed any old dialogue.
        .add_systems(
            PostUpdate,
            (music_switch, listen.pipe(play).pipe(ambience::mix)).chain(),
        );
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
            de: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/world/audio/",
                $file,
                "-de.wav"
            )),
            en: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/world/audio/",
                $file,
                "-en.wav"
            )),
        }
    };
}

mod offers;
use offers::OFFERS;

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
    recording!("tavi.boots", "tavi"),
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
enum Take {
    Greeting(usize),
    Offer(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Line {
    take: Take,
    german: bool,
}

impl Line {
    fn for_cue(cue: &str, german: bool) -> Option<Self> {
        let recording = RECORDINGS.iter().position(|pair| pair.cue == cue)?;
        Some(Self {
            take: Take::Greeting(recording),
            german,
        })
    }

    fn for_dialogue(world: &WorldClient, view: &Snapshot, speaker: &Npc) -> Option<Self> {
        let german = world.german;
        let cue = speaker.voice.as_deref()?;
        if let Some(quest) = view.quest.as_ref().filter(|q| q.from == speaker.id) {
            let recording = OFFERS.iter().position(|offer| {
                offer.id == quest.id
                    && offer.recording.cue == cue
                    && if german {
                        offer.de == quest.description.de
                    } else {
                        offer.en == quest.description.en
                    }
            })?;
            return Some(Self {
                take: Take::Offer(recording),
                german,
            });
        }
        // A personalised reunion is text, never an instruction to reuse
        // the first greeting or to send dialogue off the device for speech.
        if world.greeting.is_some() || world.follow_up.is_some() {
            return None;
        }
        Self::for_cue(cue, german)
    }

    fn source(self) -> AudioSource {
        let pair = match self.take {
            Take::Greeting(index) => &RECORDINGS[index],
            Take::Offer(index) => &OFFERS[index].recording,
        };
        let bytes = if self.german { pair.de } else { pair.en };
        AudioSource {
            bytes: bytes.into(),
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Request {
    place: Option<Place>,
    character: Option<Uuid>,
    ambience: ambience::Levels,
    line: Option<(u64, Line)>,
    gain: f32,
    dip: f32,
}

impl AdventureMix {
    /// Gameplay and the developer audition hear the same bed for a zone.
    pub(crate) const fn place_for(zone: Zone) -> Place {
        match zone {
            Zone::Town => Place::Adventure,
            Zone::Forest => Place::Whisperwood,
            Zone::Dungeon => Place::EchoVault,
            Zone::Meadow => Place::Meadow,
            Zone::Fen => Place::Fen,
            Zone::Ridge => Place::Ridge,
            Zone::Capital => Place::Capital,
            Zone::Harbor => Place::Harbor,
            Zone::Frost => Place::Frost,
            Zone::Gorge => Place::Gorge,
            Zone::Bloom => Place::Bloom,
            Zone::Summit => Place::Summit,
        }
    }
}

fn listen(
    world: Option<Res<WorldClient>>,
    settings: Option<Res<ClientSettings>>,
    prefs: Option<Res<Prefs>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut sconces: Local<ambience::Sconces>,
) -> Request {
    let mut request = Request::default();
    let Some(world) = world.filter(|w| !w.exit) else {
        return request;
    };
    if world.phase == Phase::Editor {
        request.place = Some(Place::Adventure);
        return request;
    }
    let Some(view) = world.view.as_deref() else {
        return request;
    };
    request.character = Some(view.me.id);
    if world.phase != Phase::Exploring {
        return request;
    }
    request.place = Some(AdventureMix::place_for(view.me.zone));
    if view.battling || view.paused {
        return request;
    }
    let mix = settings
        .as_ref()
        .map_or_else(AudioMix::default, |s| s.audio);
    let account = prefs
        .map_or_else(Loudness::default, |p| p.all().sound)
        .gain();
    let focused = crate::quality::focused(&windows);
    let master = account * mix.master_gain(focused);
    let ambient = mix.channel(Channel::Atmosphere);
    request.ambience = ambience::Levels::at(view, master * ambient * ambient, &mut sconces);
    let Some(line) = world
        .dialogue
        .and_then(|id| view.npcs.iter().find(|npc| npc.id == id))
        .and_then(|speaker| Line::for_dialogue(&world, view, speaker))
    else {
        return request;
    };
    request.line = Some((world.conversation, line));
    let voice = settings.map_or(1.0, |s| f32::from(s.adventure.dialogue.min(100)) / 100.);
    request.gain = master * voice * voice;
    if mix.lower_music && request.gain > 0.0 {
        request.dip = account * voice;
    }
    request
}

#[derive(Component)]
struct Speaker;

/// Keep the serial after a sound expires. A frequent interaction with the
/// same merchant should not restart their introduction on every visit.
#[derive(Default)]
struct History {
    character: Option<Uuid>,
    last: Option<(u64, Line)>,
    heard: BTreeSet<Line>,
}

fn play(
    In(request): In<Request>,
    mut commands: Commands,
    mut mix: ResMut<AdventureMix>,
    sources: Option<ResMut<Assets<AudioSource>>>,
    mut playing: Query<(Entity, Option<&mut AudioSink>), With<Speaker>>,
    mut history: Local<History>,
) -> ambience::Levels {
    let mut speech = 0.0;
    let switched = history.character != request.character;
    if switched {
        history.heard.clear();
        history.character = request.character;
    }
    let changed = switched || history.last != request.line;
    history.last = request.line;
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
    if changed
        && request.gain > 0.0
        && let Some((_, line)) = request.line
        && let Some(mut sources) = sources
        && history.heard.insert(line)
    {
        speech = request.dip;
        commands.spawn((
            Speaker,
            AudioPlayer(sources.add(line.source())),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(request.gain)),
        ));
    }
    mix.set_if_neq(AdventureMix {
        place: request.place,
        speech,
    });
    request.ambience.under_voice(speech)
}

#[cfg(test)]
mod tests;
