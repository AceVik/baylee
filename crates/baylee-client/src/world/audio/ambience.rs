//! A quiet bed per region and two near-field sounds. Distances use the
//! player's position in metres, independent of how far the camera zooms out.
//! Mix nearby fires by their strongest contribution so a cluster of props
//! cannot turn one fire loop into eight identical, much louder voices.

use baylee_world_protocol::{Footprint, Model, Point, Snapshot, Zone};
use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume},
    prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Layer {
    Market,
    Forest,
    Vault,
    Water,
    Fire,
}

impl Layer {
    const ALL: [Self; 5] = [
        Self::Market,
        Self::Forest,
        Self::Vault,
        Self::Water,
        Self::Fire,
    ];

    pub(super) fn source(self) -> AudioSource {
        let bytes: &'static [u8] = match self {
            Self::Market => include_bytes!("../../../assets/world/audio/amb-market.wav"),
            Self::Forest => include_bytes!("../../../assets/world/audio/amb-forest.wav"),
            Self::Vault => include_bytes!("../../../assets/world/audio/amb-vault.wav"),
            Self::Water => include_bytes!("../../../assets/world/audio/amb-water.wav"),
            Self::Fire => include_bytes!("../../../assets/world/audio/amb-fire.wav"),
        };
        AudioSource {
            bytes: bytes.into(),
        }
    }
}

/// The wall layout changes only on a new map. Keep mesh generation and
/// sorting out of per-frame attenuation.
#[derive(Default)]
pub(super) struct Sconces {
    walls: Vec<Footprint>,
    bowls: Vec<Vec2>,
}

impl Sconces {
    fn nearest(&mut self, walls: &[Footprint], listener: Vec2) -> f32 {
        if self.walls != walls {
            self.walls.clear();
            self.walls.extend_from_slice(walls);
            self.bowls = baylee_client_world::sconces(walls)
                .into_iter()
                .flatten()
                .map(|anchor| anchor.xz() + Vec2::Y * 0.44)
                .collect();
        }
        self.bowls
            .iter()
            .map(|&at| proximity(listener, at, 4.))
            .fold(0., f32::max)
    }
}

fn metres(at: Point) -> Vec2 {
    vec2(f32::from(at.x), f32::from(at.z)) * 0.1
}

fn proximity(listener: Vec2, at: Vec2, radius: f32) -> f32 {
    (1. - listener.distance_squared(at) / (radius * radius))
        .max(0.)
        .powi(2)
}

#[derive(Clone, Copy, Default)]
pub(super) struct Levels {
    gain: f32,
    layers: [f32; Layer::ALL.len()],
}

impl Levels {
    pub(super) fn at(view: &Snapshot, gain: f32, sconces: &mut Sconces) -> Self {
        let mut layers = [0.; Layer::ALL.len()];
        let at = metres(view.me.at);
        let mut fire = 0_f32;
        match view.me.zone {
            Zone::Town => {
                let stalls = proximity(at, vec2(0., -5.), 17.);
                layers[Layer::Market as usize] = 0.038 + 0.115 * stalls;
                // The fountain is at the origin and the canal runs east to west.
                let fountain = proximity(at, Vec2::ZERO, 8.);
                let canal = proximity(at, vec2(at.x, -11.), 7.);
                layers[Layer::Water as usize] = (0.25 * fountain).max(0.125 * canal);
            }
            Zone::Forest => layers[Layer::Forest as usize] = 0.25,
            Zone::Meadow
            | Zone::Fen
            | Zone::Ridge
            | Zone::Capital
            | Zone::Harbor
            | Zone::Frost
            | Zone::Gorge
            | Zone::Bloom
            | Zone::Summit => {}
            Zone::Dungeon => {
                layers[Layer::Vault as usize] = 0.24;
                fire = sconces.nearest(&view.obstacles, at);
            }
        }
        for gate in &view.exits {
            let post = metres(gate.at);
            for offset in [-2.39, 2.39] {
                fire = fire.max(proximity(at, post + vec2(offset, 0.88), 4.8));
            }
        }
        for prop in view
            .scenery
            .iter()
            .filter(|prop| prop.model == Model::Brazier)
        {
            fire = fire.max(proximity(at, metres(prop.at), 5.));
        }
        layers[Layer::Fire as usize] = 0.27 * fire;
        Self { gain, layers }
    }

    pub(super) fn under_voice(mut self, dip: f32) -> Self {
        self.gain *= 1. - dip * 0.58;
        self
    }
}

#[derive(Component)]
pub(super) struct Playing {
    pub layer: Layer,
    level: f32,
}

/// Region changes and proximity fade gently. A mute, duel or world exit
/// stops the loops immediately, including any sink Bevy has yet to start.
pub(super) fn mix(
    In(levels): In<Levels>,
    time: Res<Time>,
    mut commands: Commands,
    sources: Option<ResMut<Assets<AudioSource>>>,
    mut playing: Query<(Entity, &mut Playing, Option<&mut AudioSink>)>,
) {
    let Some(mut sources) = sources else { return };
    let mut pending = levels.layers;
    let rise = 1. - (-time.delta_secs() / 0.38).exp();
    for (entity, mut sound, sink) in &mut playing {
        let target = std::mem::take(&mut pending[sound.layer as usize]) * levels.gain;
        sound.level += (target - sound.level) * rise;
        if levels.gain <= 0. || (target <= 0. && sound.level < 0.0005) {
            if let Some(sink) = sink {
                sink.stop();
            }
            commands.entity(entity).try_despawn();
        } else if let Some(mut sink) = sink
            && (sink.volume().to_linear() - sound.level).abs() > 0.0001
        {
            sink.set_volume(Volume::Linear(sound.level));
        }
    }
    for (layer, level) in Layer::ALL.into_iter().zip(pending) {
        let target = level * levels.gain;
        if target > 0.001 {
            let level = target * rise;
            commands.spawn((
                Playing { layer, level },
                AudioPlayer(sources.add(layer.source())),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(level)),
            ));
        }
    }
}
