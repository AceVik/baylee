//! The recordings as plain data: which file each scene plays, how it loops,
//! and how one gives way to another.
//!
//! Every build has this list. A native build also holds the files and mixes
//! them itself (`recorded`); the browser build fetches them beside the page
//! and lets the browser play them by the same numbers, so both sound alike.
use super::Scene;

/// One gain for the whole soundtrack: +2.9 dB. It was measured against the
/// synthesised score the recordings replaced (18.11.2026), so that a device's
/// volume means what it always did; the files keep their own levelling.
pub const GAIN: f32 = 1.396;
/// A scene change's equal-power cross-fade, in seconds.
pub const SCENE_FADE: f32 = 1.2;
/// An ending's own fade-in: the cuts open with their own short fade and the
/// victory with the fanfare, so they come in quickly while the bed before
/// them still fades over [`SCENE_FADE`].
pub const ENDING_FADE_IN: f32 = 0.25;
/// A stinger's fade-in; the files carry their own fades.
pub const STINGER_FADE_IN: f32 = 0.01;
/// How far the bed ducks under a stinger: −7 dB.
pub const DUCK_FLOOR: f32 = 0.446_683_6;
/// Seconds from full level to the duck's floor.
pub const DUCK_DOWN: f32 = 0.08;
/// Seconds from the duck's floor back to full level.
pub const DUCK_BACK: f32 = 1.2;

/// The recordings, in library order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)] // named after the scene or the moment they play
pub enum Track {
    Title,
    Lobby,
    Combat,
    Tower,
    Adventure,
    Whisperwood,
    EchoVault,
    Meadow,
    Fen,
    Ridge,
    Capital,
    Harbor,
    Frost,
    Gorge,
    Bloom,
    Summit,
    Victory,
    Defeat,
    Draw,
    StingerCall,
    StingerEpic,
}

impl Track {
    /// All of them.
    pub const ALL: [Self; 21] = [
        Self::Title,
        Self::Lobby,
        Self::Combat,
        Self::Tower,
        Self::Adventure,
        Self::Whisperwood,
        Self::EchoVault,
        Self::Meadow,
        Self::Fen,
        Self::Ridge,
        Self::Capital,
        Self::Harbor,
        Self::Frost,
        Self::Gorge,
        Self::Bloom,
        Self::Summit,
        Self::Victory,
        Self::Defeat,
        Self::Draw,
        Self::StingerCall,
        Self::StingerEpic,
    ];

    /// Seconds its head overlaps its own tail when it loops; `None` plays
    /// once.
    #[must_use]
    pub const fn overlap(self) -> Option<f32> {
        match self {
            Self::Title => Some(6.0),
            Self::Lobby | Self::Combat => Some(4.0),
            Self::Tower => Some(5.0),
            Self::Adventure
            | Self::Whisperwood
            | Self::EchoVault
            | Self::Meadow
            | Self::Fen
            | Self::Ridge
            | Self::Capital
            | Self::Harbor
            | Self::Frost
            | Self::Gorge
            | Self::Bloom
            | Self::Summit => Some(3.5),
            _ => None,
        }
    }

    /// The bed a scene plays.
    #[must_use]
    pub const fn bed(scene: Scene) -> Option<Self> {
        match scene {
            Scene::FrontDoor => Some(Self::Title),
            Scene::Lobby | Scene::Build => Some(Self::Lobby),
            Scene::Tower => Some(Self::Tower),
            Scene::Adventure => Some(Self::Adventure),
            Scene::Whisperwood => Some(Self::Whisperwood),
            Scene::EchoVault => Some(Self::EchoVault),
            Scene::Meadow => Some(Self::Meadow),
            Scene::Fen => Some(Self::Fen),
            Scene::Ridge => Some(Self::Ridge),
            Scene::Capital => Some(Self::Capital),
            Scene::Harbor => Some(Self::Harbor),
            Scene::Frost => Some(Self::Frost),
            Scene::Gorge => Some(Self::Gorge),
            Scene::Bloom => Some(Self::Bloom),
            Scene::Summit => Some(Self::Summit),
            Scene::Table => Some(Self::Combat),
            Scene::Victory => Some(Self::Victory),
            Scene::Defeat => Some(Self::Defeat),
            Scene::Draw => Some(Self::Draw),
            Scene::Opening => None,
        }
    }

    /// The stinger a request asks for over the table's bed.
    #[must_use]
    pub const fn stinger(epic: bool) -> Self {
        if epic {
            Self::StingerEpic
        } else {
            Self::StingerCall
        }
    }
}

/// Each recording's file under `art/baylee/`, and, in a native build, its
/// bytes.
macro_rules! files {
    ($($track:ident => $path:literal,)*) => {
        impl Track {
            /// Its Ogg-Opus file, as a path under `art/baylee/`.
            #[must_use]
            pub const fn file(self) -> &'static str {
                match self {
                    $(Self::$track => $path,)*
                }
            }

            #[cfg(not(target_arch = "wasm32"))]
            pub(super) const fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$track => include_bytes!(concat!("../../../../art/baylee/", $path)),)*
                }
            }
        }
    };
}

files! {
    Title => "score/out/title.opus",
    Lobby => "score/out/lobby.opus",
    Combat => "score/out/combat.opus",
    Tower => "score/out/tower.opus",
    Adventure => "world/audio/sonnenhain.opus",
    Whisperwood => "world/audio/whisperwood.opus",
    EchoVault => "world/audio/vault.opus",
    Meadow => "world/audio/meadow.opus",
    Fen => "world/audio/fen.opus",
    Ridge => "world/audio/ridge.opus",
    Capital => "world/audio/capital.opus",
    Harbor => "world/audio/harbor.opus",
    Frost => "world/audio/frost.opus",
    Gorge => "world/audio/gorge.opus",
    Bloom => "world/audio/bloom.opus",
    Summit => "world/audio/summit.opus",
    Victory => "score/out/victory.opus",
    Defeat => "score/out/defeat.opus",
    Draw => "score/out/draw.opus",
    StingerCall => "score/out/stinger_call.opus",
    StingerEpic => "score/out/stinger_epic.opus",
}
