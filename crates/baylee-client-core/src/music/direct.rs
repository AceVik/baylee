//! What the music is asked to play, decided from what the player can see.
//!
//! [`direct`] is a pure function of the screen, the [`PlayerView`] and a small
//! memory of the previous view: nothing here reads the engine, a socket or a
//! clock. A `LocalHost` game ("play the house", offline) fills the view
//! exactly as a hosted one does, so both sound the same by construction.
//!
//! The answer is a [`ScoreRequest`], packed into one word that the audio side
//! reads atomically ([`super::ScoreControl`]): the scene, and the leitmotif
//! stingers as a counter that moves on the rising edge of a genuinely epic
//! moment ([`Stinger`]), never in a game's first [`STINGER_GRACE`] seconds and
//! at most once in [`STINGER_COOLDOWN`] seconds, with nothing but `dt` for a
//! clock.
#![allow(clippy::cast_precision_loss)] // small board counts and life totals
use crate::season::Look;
use baylee_core::types::TypeSet;
use baylee_view::{ObjectStatus, PlayerView};

/// Where the player is: the screens outside a game, and a game's phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Signing in: the geode's front door.
    FrontDoor,
    /// The lobby's tables and decks.
    Lobby,
    /// Building a deck.
    Build,
    /// A Tower run's screens outside a duel: its overview, shop and reward.
    Tower,
    /// Creating a character or exploring Sonnenhain.
    Adventure,
    /// Following the northern trail in Whisperwood.
    Whisperwood,
    /// Below the ruins, in the Echo Vault.
    EchoVault,
    /// The Amberfields' mill road.
    Meadow,
    /// The marshes of Reedfen.
    Fen,
    /// Embercrest's old mines.
    Ridge,
    /// Starhaven's High Town.
    Capital,
    /// Starhaven's docks.
    Harbor,
    /// Frostwood's frozen lakes.
    Frost,
    /// The oasis in Sunrift.
    Gorge,
    /// The moonlit grove.
    Bloom,
    /// Stormcrown's shattered battlements.
    Summit,
    /// A table being prepared beneath its loading cover (silence; the table's music waits).
    Opening,
    /// A game on screen after the loading screen has cleared.
    Table,
    /// A game over, its result on screen.
    Finished,
}

/// How a game ended, from this chair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// This seat (or its team) won.
    Victory,
    /// Nobody won.
    Draw,
    /// Somebody else won.
    Defeat,
}

impl Ending {
    /// The ending a result means from a chair: `won()` of
    /// [`crate::interaction::Outcome`].
    #[must_use]
    pub const fn of(won: Option<bool>) -> Self {
        match won {
            Some(true) => Self::Victory,
            Some(false) => Self::Defeat,
            None => Self::Draw,
        }
    }
}

/// The scene the music is asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Scene {
    /// The sign-in screen: the title.
    #[default]
    FrontDoor = 0,
    /// The lobby.
    Lobby = 1,
    /// Deck building shares the lobby's bed.
    Build = 2,
    /// A table opening beneath the loading screen: silence before the table's
    /// music.
    Opening = 3,
    /// A game.
    Table = 4,
    /// The victory.
    Victory = 5,
    /// The draw.
    Draw = 6,
    /// The defeat.
    Defeat = 7,
    /// A Tower run outside a duel.
    Tower = 8,
    /// Sonnenhain.
    Adventure = 9,
    /// Whisperwood.
    Whisperwood = 10,
    /// Echo Vault.
    EchoVault = 11,
    /// Amberfields.
    Meadow = 12,
    /// Reedfen.
    Fen = 13,
    /// Embercrest.
    Ridge = 14,
    /// Starhaven's High Town.
    Capital = 15,
    /// Starhaven's docks.
    Harbor = 16,
    /// Frostwood.
    Frost = 17,
    /// Sunrift.
    Gorge = 18,
    /// The moonlit grove.
    Bloom = 19,
    /// Stormcrown.
    Summit = 20,
    /// The lobby and deck building in December.
    LobbyChristmas = 21,
    /// The same in the first days of the year.
    LobbyNewYear = 22,
}

impl Scene {
    const fn of(value: u32) -> Self {
        match value {
            1 => Self::Lobby,
            2 => Self::Build,
            3 => Self::Opening,
            4 => Self::Table,
            5 => Self::Victory,
            6 => Self::Draw,
            7 => Self::Defeat,
            8 => Self::Tower,
            9 => Self::Adventure,
            10 => Self::Whisperwood,
            11 => Self::EchoVault,
            12 => Self::Meadow,
            13 => Self::Fen,
            14 => Self::Ridge,
            15 => Self::Capital,
            16 => Self::Harbor,
            17 => Self::Frost,
            18 => Self::Gorge,
            19 => Self::Bloom,
            20 => Self::Summit,
            21 => Self::LobbyChristmas,
            22 => Self::LobbyNewYear,
            _ => Self::FrontDoor,
        }
    }

    /// The scene as this season plays it: the lobby and deck building have a
    /// list of their own for each look, everywhere else sounds as always.
    #[must_use]
    pub const fn in_season(self, look: Look) -> Self {
        match (self, look) {
            (Self::Lobby | Self::Build, Look::Christmas) => Self::LobbyChristmas,
            (Self::Lobby | Self::Build, Look::NewYear) => Self::LobbyNewYear,
            _ => self,
        }
    }

    /// Whether it is one of the three endings.
    #[must_use]
    pub const fn ending(self) -> bool {
        matches!(self, Self::Victory | Self::Draw | Self::Defeat)
    }
}

/// One request to the music: everything the audio side needs, in one word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScoreRequest {
    /// The scene.
    pub scene: Scene,
    /// Counts leitmotif stingers asked for (mod 8); the audio side plays
    /// one on a change.
    pub stingers: u8,
    /// The latest stinger is the epic one (else the call).
    pub stinger_epic: bool,
    /// Which piece of a list opens it (mod 8, and mod the list), so that not
    /// every day begins with the same one.
    pub opening: u8,
}

impl ScoreRequest {
    /// The request as one word: scene 0–4, stingers 5–7, the stinger's kind 8,
    /// the opening piece 9–11.
    #[must_use]
    pub fn pack(self) -> u32 {
        u32::from(self.scene as u8)
            | u32::from(self.stingers & 7) << 5
            | u32::from(self.stinger_epic) << 8
            | u32::from(self.opening & 7) << 9
    }

    /// The request a word holds.
    #[must_use]
    pub fn unpack(word: u32) -> Self {
        #[allow(clippy::cast_possible_truncation)] // masked to three bits
        let (stingers, opening) = ((word >> 5 & 7) as u8, (word >> 9 & 7) as u8);
        Self {
            scene: Scene::of(word & 31),
            stingers,
            stinger_epic: word >> 8 & 1 == 1,
            opening,
        }
    }
}

/// What the table shows, as far as the stingers ask.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one view
struct Reading {
    /// How tense the game is, 0 to 1.
    tension: f32,
    /// Creatures are attacking.
    combat: bool,
    /// At least one attacker has been blocked.
    blockers: bool,
    /// A big spell is on the stack, or 3+ items are stacked.
    big_spell: bool,
    /// A life total is low.
    low_life: bool,
    /// A board reads as lethal (a reading of the public board, not the
    /// engine's).
    lethal: bool,
    /// It is this seat's turn.
    own_turn: bool,
    /// A player is about to lose (an empty library, commander damage).
    about_to_lose: bool,
    /// Live items on the stack.
    stack_depth: usize,
    /// Action and stack intensity, 0 to 1.
    action: f32,
}

impl Reading {
    /// Unified 0..=1 intensity combining stack depth, action flurry, combat and danger.
    fn epicness(self) -> f32 {
        let stack_floor = match self.stack_depth {
            0 => 0.0,
            1 => 0.22,
            2 => 0.48,
            3 => 0.76,
            _ => 0.96,
        };
        let combat = if self.combat {
            if self.blockers { 0.46 } else { 0.36 }
        } else {
            0.0
        };
        let danger = if self.lethal || self.about_to_lose {
            0.82
        } else if self.low_life {
            0.62
        } else {
            0.0
        };
        self.action
            .max(self.tension * 0.92)
            .max(stack_floor)
            .max(combat)
            .max(danger)
            .clamp(0.0, 1.0)
    }
}

/// What [`direct`] remembers between calls: the previous view's counts, the
/// decaying activity, recent spell and ability flurry, and the stingers.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    seq: Option<u64>,
    life: i32,
    objects: usize,
    stack: usize,
    /// Activity: bursts of life lost and board and stack changes, decaying
    /// with a nine-second time constant.
    activity: f32,
    /// Short-term spell, ability and combat flurry, decaying over 4.5
    /// seconds.
    flurry: f32,
    losses: usize,
    opening: bool,
    /// Seconds this game has been on the table.
    table_time: f32,
    /// Seconds since the last stinger; `None` before the first.
    since_stinger: Option<f32>,
    /// The peaks the last reading at the table showed.
    peaks: Peaks,
    /// The epic causes that have played their stinger this game.
    played: Peaks,
    /// Leitmotif stingers asked for, kept across games (mod 8).
    stingers: u8,
    stinger_epic: bool,
}

/// No stinger in a game's first seconds: the table is still being laid.
pub const STINGER_GRACE: f32 = 20.0;
/// At least this many seconds between two stingers.
pub const STINGER_COOLDOWN: f32 = 45.0;
/// The epicness from which a game reads as epic.
const EPIC: f32 = 0.95;
/// The tension from which a big spell is a peak.
const PEAK_TENSION: f32 = 0.5;

/// Which of the title melody's two phrases a moment calls for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stinger {
    /// The first fanfare phrase: a lesser peak.
    Call,
    /// The crescendo into the final fanfare: the game is about to be decided.
    Epic,
}

/// The moments a stinger answers, as one reading of the table shows them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // edges by nature
struct Peaks {
    /// The board reads lethal.
    lethal: bool,
    /// A player is about to lose.
    doomed: bool,
    /// The game's epicness is at its top.
    epic: bool,
    /// A big spell on the stack at high tension.
    big: bool,
    /// This seat attacks a player who is low or dead on board.
    charge: bool,
}

impl Peaks {
    fn of(table: Reading) -> Self {
        Self {
            lethal: table.lethal,
            doomed: table.about_to_lose,
            epic: table.epicness() >= EPIC,
            big: table.big_spell && table.tension >= PEAK_TENSION,
            charge: table.combat && table.own_turn && (table.lethal || table.low_life),
        }
    }
}

/// The stinger a change of peaks calls for: only a moment that has just
/// begun (a rising edge), the epic one before the call. An epic cause plays
/// once a game (`played`): the board's lethal reading follows the active
/// player, so on a stalled board it falls and rises every turn, and the
/// epic stinger is for the first time it reads so.
fn stinger(before: Peaks, now: Peaks, played: Peaks) -> Option<Stinger> {
    let rose = |was: bool, is: bool| is && !was;
    if (rose(before.lethal, now.lethal) && !played.lethal)
        || (rose(before.doomed, now.doomed) && !played.doomed)
        || (rose(before.epic, now.epic) && !played.epic)
    {
        Some(Stinger::Epic)
    } else if rose(before.big, now.big) || rose(before.charge, now.charge) {
        Some(Stinger::Call)
    } else {
        None
    }
}

/// How tense a view is, 0 to 1, and what is going on in it (design §3.1):
/// combat, stack depth, a big spell, low life and a player about to lose add
/// up; the decaying activity and flurry come on top in [`direct`].
fn reading(view: &PlayerView) -> Reading {
    let mut tension = 0.0;
    let mut table = Reading::default();
    let attackers = view.combat.attackers.len();
    table.blockers = view.combat.attackers.iter().any(|a| a.blocked);
    if attackers > 0 {
        table.combat = true;
        tension += 0.25 + 0.05 * attackers.saturating_sub(2) as f32;
    }
    let stack_len = view.stack.len();
    table.stack_depth = stack_len;
    if view.stack.iter().any(|object| object.mana_value >= 5) || stack_len >= 3 {
        table.big_spell = true;
        tension += 0.2;
    } else if stack_len == 1 {
        tension += 0.08;
    }
    if stack_len >= 2 {
        tension += (stack_len - 1).min(4) as f32 * 0.14;
    }
    let playing = || view.seats.iter().filter(|seat| !seat.has_lost());
    let low = |life: i32, poison: u16| life <= 5 || poison >= 8;
    if playing().any(|seat| seat.player == view.seat && low(seat.life, seat.poison)) {
        table.low_life = true;
        tension += 0.4;
    } else if playing().any(|seat| low(seat.life, seat.poison)) {
        table.low_life = true;
        tension += 0.3;
    }
    let commander_close =
        |seat: &baylee_view::SeatView| seat.commander_damage.iter().any(|hit| hit.amount >= 18);
    if playing().any(|seat| seat.library_count <= 2 || commander_close(seat)) {
        table.about_to_lose = true;
        tension += 0.2;
    }
    // Lethal on board, as the public board reads: the active player's
    // untapped creatures that may attack reach a living opponent's life.
    let power: i32 = view
        .battlefield
        .iter()
        .filter(|object| {
            view.is_active(object.controller)
                && object.types.contains(TypeSet::CREATURE)
                && !object.status.contains(ObjectStatus::TAPPED)
                && !object.summoning_sick
        })
        .filter_map(|object| object.power)
        .map(|power| i32::from(power.max(0)))
        .sum();
    table.lethal =
        power > 0 && playing().any(|seat| !view.is_active(seat.player) && power >= seat.life);
    table.own_turn = view.is_active(view.seat);

    let stack_drive = match stack_len {
        0 => 0.0,
        1 => 0.20,
        2 => 0.42,
        3 => 0.62,
        4 => 0.80,
        _ => 0.92,
    } + if view.stack.iter().any(|object| object.mana_value >= 5) {
        0.10
    } else {
        0.0
    };
    let combat_drive = if table.combat {
        0.34 + 0.05 * attackers.min(5) as f32 + if table.blockers { 0.10 } else { 0.0 }
    } else {
        0.0
    };
    let board_drive = (view.battlefield.len().min(14) as f32 / 14.0) * 0.14
        + (view.turn.saturating_sub(1).min(8) as f32 / 8.0) * 0.08;
    let danger_drive = if table.lethal || table.about_to_lose {
        0.44
    } else if table.low_life {
        0.28
    } else {
        0.0
    };
    table.action = stack_drive + combat_drive + board_drive + danger_drive;
    table.tension = tension;
    table
}

/// One reading at the table: its peaks' rising edges move the stinger
/// counter on, past the game's grace and the last stinger's cooldown. An edge
/// inside either is dropped, not kept.
fn listen_for_stingers(table: Reading, memory: &mut Memory, dt: f32) {
    memory.table_time += dt;
    let now = Peaks::of(table);
    let edge = stinger(memory.peaks, now, memory.played);
    memory.peaks = now;
    let rested = memory
        .since_stinger
        .is_none_or(|since| since >= STINGER_COOLDOWN);
    if let Some(kind) = edge.filter(|_| rested && memory.table_time >= STINGER_GRACE) {
        memory.stingers = memory.stingers.wrapping_add(1) & 7;
        memory.stinger_epic = kind == Stinger::Epic;
        memory.since_stinger = Some(0.0);
        if kind == Stinger::Epic {
            // Every epic cause standing now has had its moment.
            memory.played.lethal |= now.lethal;
            memory.played.doomed |= now.doomed;
            memory.played.epic |= now.epic;
        }
    }
}

impl From<Place> for Scene {
    fn from(place: Place) -> Self {
        match place {
            Place::FrontDoor => Self::FrontDoor,
            Place::Lobby => Self::Lobby,
            Place::Build => Self::Build,
            Place::Tower => Self::Tower,
            Place::Adventure => Self::Adventure,
            Place::Whisperwood => Self::Whisperwood,
            Place::EchoVault => Self::EchoVault,
            Place::Meadow => Self::Meadow,
            Place::Fen => Self::Fen,
            Place::Ridge => Self::Ridge,
            Place::Capital => Self::Capital,
            Place::Harbor => Self::Harbor,
            Place::Frost => Self::Frost,
            Place::Gorge => Self::Gorge,
            Place::Bloom => Self::Bloom,
            Place::Summit => Self::Summit,
            Place::Opening => Self::Opening,
            Place::Table | Place::Finished => Self::Table,
        }
    }
}

/// The music's request for this frame. `dt` is the frame's length in
/// seconds; the activity and spell flurry decay over it.
pub fn direct(
    place: Place,
    view: Option<&PlayerView>,
    ending: Option<Ending>,
    memory: &mut Memory,
    dt: f32,
) -> ScoreRequest {
    let dt = dt.max(0.0);
    memory.since_stinger = memory.since_stinger.map(|since| since + dt);
    memory.activity *= (-dt / 9.0).exp();
    memory.flurry *= (-dt / 4.5).exp();
    if place == Place::Opening && !memory.opening {
        // A new game's grace starts when its table is laid.
        memory.table_time = 0.0;
        memory.peaks = Peaks::default();
        memory.played = Peaks::default();
    }
    memory.opening = place == Place::Opening;
    if !matches!(place, Place::Table | Place::Finished | Place::Opening) {
        // A game left behind: the next one starts from nothing.
        *memory = Memory {
            stingers: memory.stingers,
            stinger_epic: memory.stinger_epic,
            ..Memory::default()
        };
    }
    if let Some(view) = view.filter(|_| matches!(place, Place::Table | Place::Finished)) {
        let table = witness(view, memory);
        if place == Place::Table {
            listen_for_stingers(table, memory, dt);
        }
    }
    ScoreRequest {
        scene: match ending {
            Some(Ending::Victory) => Scene::Victory,
            Some(Ending::Draw) => Scene::Draw,
            Some(Ending::Defeat) => Scene::Defeat,
            None => place.into(),
        },
        stingers: memory.stingers,
        stinger_epic: memory.stinger_epic,
        opening: 0,
    }
}

/// The table as this view shows it, with what has just happened on it: a new
/// snapshot adds a burst to the activity and the flurry, a repeated one
/// nothing.
fn witness(view: &PlayerView, memory: &mut Memory) -> Reading {
    if memory.seq != Some(view.seq) {
        let life = view.seats.iter().map(|seat| seat.life).sum::<i32>();
        let losses = view.seats.iter().filter(|seat| seat.has_lost()).count();
        if memory.seq.is_some() {
            let stack_delta = memory.stack.abs_diff(view.stack.len()) as f32;
            let board_delta = memory.objects.abs_diff(view.battlefield.len()) as f32;
            let life_loss = (memory.life - life).max(0) as f32;
            let burst = life_loss * 0.04 + board_delta * 0.04 + stack_delta * 0.06;
            memory.activity = (memory.activity + burst.min(0.3)).min(0.3);
            let flurry_step = stack_delta * 0.055 + board_delta * 0.035 + life_loss * 0.025;
            memory.flurry = (memory.flurry + flurry_step.min(0.18)).min(0.22);
            if view.seats.len() > 2 && losses > memory.losses {
                memory.activity = (memory.activity + 0.2).min(0.3);
            }
        }
        memory.losses = losses;
        memory.seq = Some(view.seq);
        memory.life = life;
        memory.objects = view.battlefield.len();
        memory.stack = view.stack.len();
    }
    let table = reading(view);
    Reading {
        tension: (table.tension + memory.activity).clamp(0.0, 1.0),
        action: (table.action + memory.flurry).clamp(0.0, 1.0),
        ..table
    }
}

#[cfg(test)]
mod tests;
