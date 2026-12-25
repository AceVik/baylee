//! The recordings as plain data: which files each scene plays, what follows
//! each, and how one gives way to another.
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
/// The cross-fade between two of the lobby's own lists, in seconds: the season
/// turns while somebody listens.
pub const SEASON_FADE: f32 = 5.0;
/// How much of a piece must be left for the lobby to go on with it after a
/// game, in seconds; with less the next one of its list begins.
pub const WORTH_GOING_ON: f32 = 20.0;
/// How far the bed ducks under a stinger: −7 dB.
pub const DUCK_FLOOR: f32 = 0.446_683_6;
/// Seconds from full level to the duck's floor.
pub const DUCK_DOWN: f32 = 0.08;
/// Seconds from the duck's floor back to full level.
pub const DUCK_BACK: f32 = 1.2;

/// How long two pieces of a list overlap, in seconds.
pub const PIECE_FADE: f32 = 4.0;

/// The library: the recordings that belong to one scene or moment, and the
/// lobby's playlists. Each has its Ogg-Opus file under `art/baylee/`, whose
/// bytes a native build holds.
macro_rules! library {
    (
        alone { $($track:ident => $path:literal,)* }
        lists { $({ $($piece:ident => $file:literal,)* })* }
    ) => {
        /// The recordings, in library order.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[allow(missing_docs)] // named after the scene or the moment they play
        pub enum Track {
            $($track,)*
            $($($piece,)*)*
        }

        /// The lobby's playlists, one for each [`Look`](crate::season::Look) in
        /// its order. A piece is in one list only and in it once, so that what
        /// follows it is known from the piece alone ([`Track::next`]) and is
        /// never itself.
        pub const LISTS: [&[Track]; 3] = [$(&[$(Track::$piece,)*]),*];

        impl Track {
            /// All of them.
            pub const ALL: &'static [Self] = &[
                $(Self::$track,)*
                $($(Self::$piece,)*)*
            ];

            /// Its Ogg-Opus file, as a path under `art/baylee/`.
            #[must_use]
            pub const fn file(self) -> &'static str {
                match self {
                    $(Self::$track => $path,)*
                    $($(Self::$piece => $file,)*)*
                }
            }

            /// Whether it is a piece of a playlist.
            const fn listed(self) -> bool {
                matches!(self, $($(Self::$piece)|*)|*)
            }

            #[cfg(not(target_arch = "wasm32"))]
            pub(super) const fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$track => include_bytes!(concat!("../../../../art/baylee/", $path)),)*
                    $($(Self::$piece => include_bytes!(concat!("../../../../art/baylee/", $file)),)*)*
                }
            }
        }
    };
}

// A piece joins or leaves a playlist with its line here and its file. The
// browser's page carries every file of `score/out`. A new one is decoded whole
// once: `cargo test -p baylee-client-core --lib playlist_decodes_whole -- --ignored`.
library! {
    alone {
        Title => "score/out/title.opus",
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
    lists {
        // The whole year.
        {
            Lobby => "score/out/lobby.opus",
            Fireside => "score/out/lobby-fireside.opus",
            Travelling => "score/out/lobby-travelling.opus",
            CardTable => "score/out/lobby-card-table.opus",
        }
        // Christmas.
        {
            TavernEve => "score/out/christmas-eve-in-the-tavern.opus",
            StilleNacht => "score/out/stille-nacht.opus",
            RoundDance => "score/out/christmas-round-dance.opus",
            DeckTheHalls => "score/out/deck-the-halls.opus",
            SnowAndHearth => "score/out/christmas-snow-and-hearth.opus",
            OTannenbaum => "score/out/o-tannenbaum.opus",
            MarketDance => "score/out/christmas-market-dance.opus",
            EsIstEinRos => "score/out/es-ist-ein-ros.opus",
            Lullaby => "score/out/christmas-lullaby.opus",
            GodRestYe => "score/out/god-rest-ye.opus",
            WinterHymn => "score/out/christmas-winter-hymn.opus",
            Greensleeves => "score/out/greensleeves.opus",
            OldHymn => "score/out/christmas-old-hymn.opus",
        }
        // The new year.
        {
            AuldLangSyne => "score/out/auld-lang-syne.opus",
            NewYearDance => "score/out/new-year-dance.opus",
            NewYearMorning => "score/out/new-year-morning-b.opus",
        }
    }
}

impl Track {
    /// Seconds the head of what follows overlaps its tail, its own head when it
    /// loops; `None` plays once.
    #[must_use]
    pub const fn overlap(self) -> Option<f32> {
        match self {
            Self::Title => Some(6.0),
            Self::Combat => Some(4.0),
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
            _ if self.listed() => Some(PIECE_FADE),
            _ => None,
        }
    }

    /// What a scene plays: one recording, or a list whose pieces follow each
    /// other for as long as the scene stands. Nothing is silence.
    #[must_use]
    pub const fn pieces(scene: Scene) -> &'static [Self] {
        match scene {
            Scene::FrontDoor => &[Self::Title],
            Scene::Lobby | Scene::Build => LISTS[0],
            Scene::LobbyChristmas => LISTS[1],
            Scene::LobbyNewYear => LISTS[2],
            Scene::Tower => &[Self::Tower],
            Scene::Adventure => &[Self::Adventure],
            Scene::Whisperwood => &[Self::Whisperwood],
            Scene::EchoVault => &[Self::EchoVault],
            Scene::Meadow => &[Self::Meadow],
            Scene::Fen => &[Self::Fen],
            Scene::Ridge => &[Self::Ridge],
            Scene::Capital => &[Self::Capital],
            Scene::Harbor => &[Self::Harbor],
            Scene::Frost => &[Self::Frost],
            Scene::Gorge => &[Self::Gorge],
            Scene::Bloom => &[Self::Bloom],
            Scene::Summit => &[Self::Summit],
            Scene::Table => &[Self::Combat],
            Scene::Victory => &[Self::Victory],
            Scene::Defeat => &[Self::Defeat],
            Scene::Draw => &[Self::Draw],
            Scene::Opening => &[],
        }
    }

    /// What comes after this recording: the next piece of its list, the same
    /// one again, or nothing.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        self.overlap()?;
        let next = LISTS.into_iter().find_map(|list| {
            let at = list.iter().position(|piece| *piece == self)?;
            Some(list[(at + 1) % list.len()])
        });
        Some(next.unwrap_or(self))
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
