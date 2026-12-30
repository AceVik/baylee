//! A table has one game type. Deck formats and table modes are separate.
//! Only a type that cannot be inferred from the old fields goes on the wire.

use super::{FormatId, GamePreset, PresetError, RoomSetup, TableModes};
use crate::ids::{PlayerId, SeatSet};
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The game the seats play, independent of how each deck was built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameType {
    /// Two individual players.
    Duel,
    /// Three or more individual players.
    FreeForAll,
    /// Assigned sides with individual turns and totals.
    Teams,
    /// Two pairs with shared turns and totals.
    TwoHeadedGiant,
    /// Defeat both seats across the table.
    Star,
    /// A Baron, a Traitor and the Peasants.
    Traitor,
    /// Two Emperors with two generals each.
    Emperor,
    /// One against the others, without schemes.
    Archenemy,
    /// Teams disclosed during play.
    HiddenTeams,
}

/// Public settings only. A deal, including a player's own undisclosed team,
/// belongs to the engine and has no representation here.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpecialGameType {
    /// Five fixed seats, each with two opponents.
    Star,
    /// The table's starting totals and truce.
    Traitor(TraitorSettings),
    /// Two teams of three, with a choice of spell and ability range.
    Emperor(EmperorSettings),
    /// One against the rest.
    Archenemy(ArchenemySettings),
    /// The sizes and reveal window, never the assignments.
    HiddenTeams(HiddenTeamsSettings),
}

/// A scheme-free table. Life totals are per player, even with commanders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ArchenemySettings {
    /// Zero-based chair, independent of who hosts the table.
    pub boss: u8,
    /// Defaults to twice the deck format's life.
    pub boss_life: Option<i32>,
    /// Defaults to the deck format's life for each ally.
    pub ally_life: Option<i32>,
}

impl ArchenemySettings {
    fn valid(self, chairs: usize) -> bool {
        usize::from(self.boss) < chairs
            && [self.boss_life, self.ally_life]
                .into_iter()
                .flatten()
                .all(|life| (1..=999).contains(&life))
    }

    /// The two defaults are independent of each other.
    #[must_use]
    pub fn life(self, chair: usize, format_life: i32) -> i32 {
        if chair == usize::from(self.boss) {
            self.boss_life.unwrap_or(format_life.saturating_mul(2))
        } else {
            self.ally_life.unwrap_or(format_life)
        }
    }
}

/// How far spells and abilities reach. Combat always uses neighbours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmperorRange {
    /// The ordinary range of a team table.
    #[default]
    Wide,
    /// CR 801 and 809.3. Count live seats when the turn begins.
    Official,
}

/// Public settings for the fixed six-seat formation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EmperorSettings {
    /// Omit for unrestricted play.
    pub range: EmperorRange,
}

/// The two starting totals are independent. Omitted totals use the
/// format's starting life for the people and twice that for the Baron.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TraitorSettings {
    /// Starting life of each Peasant and of the Traitor.
    pub starting_life: Option<i32>,
    /// Starting life of the Baron.
    pub baron_life: Option<i32>,
    /// Full rounds of truce. Zero means no truce.
    pub truce_rounds: u16,
}

/// The one card a seat may see from the deal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Public from the deal.
    Baron,
    /// Loyal to the people.
    Peasant,
    /// Plays as a Peasant until revealed.
    Traitor,
}

/// All the information about a Traitor deal that belongs on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TraitorTable {
    /// The one face-up card at the start.
    pub baron: PlayerId,
    /// Full or partial rounds of truce remaining.
    pub truce: u16,
    /// Once the Traitor turns up, every other card is known too.
    pub revealed: Option<PlayerId>,
    /// The Baron and the revealed Traitor share the Baron's total.
    pub shared: bool,
}

impl TraitorTable {
    /// A role anyone may read, including a watcher.
    #[must_use]
    pub fn role(self, seat: PlayerId) -> Option<Role> {
        if seat == self.baron {
            Some(Role::Baron)
        } else {
            self.revealed.map(|t| {
                if seat == t {
                    Role::Traitor
                } else {
                    Role::Peasant
                }
            })
        }
    }

    /// Which side controls this seat's permanents for the truce and combat.
    #[must_use]
    pub fn barons_side(self, seat: PlayerId) -> bool {
        seat == self.baron || Some(seat) == self.revealed
    }
}

impl TraitorSettings {
    fn valid(&self) -> bool {
        [self.starting_life, self.baron_life]
            .into_iter()
            .flatten()
            .all(|life| (1..=999).contains(&life))
    }
}

impl Default for TraitorSettings {
    fn default() -> Self {
        Self {
            starting_life: None,
            baron_life: None,
            truce_rounds: 3,
        }
    }
}

/// The public rules for revealing teams after the opening hands are kept.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiddenTeamsSettings {
    /// Number of seats on each team.
    pub sizes: Vec<u8>,
    /// How many cards at the top of a library can carry the reveal.
    #[serde(default = "reveal_window")]
    pub top_cards: u16,
}

impl HiddenTeamsSettings {
    /// A partition into at least two nonempty teams, with a positive window.
    #[must_use]
    pub fn valid_for(&self, chairs: usize) -> bool {
        self.top_cards > 0
            && (2..=8).contains(&chairs)
            && (2..=chairs).contains(&self.sizes.len())
            && !self.sizes.contains(&0)
            && self.sizes.iter().copied().map(usize::from).sum::<usize>() == chairs
    }
}

const fn reveal_window() -> u16 {
    10
}

impl SpecialGameType {
    /// Only tables playing CR 801 need the inventory and draw policy.
    #[must_use]
    pub const fn limits_range(&self) -> bool {
        matches!(
            self,
            Self::Emperor(EmperorSettings {
                range: EmperorRange::Official
            })
        )
    }

    /// The row of the table that applies to these settings.
    #[must_use]
    pub const fn kind(&self) -> GameType {
        match self {
            Self::Star => GameType::Star,
            Self::Traitor(_) => GameType::Traitor,
            Self::Emperor(_) => GameType::Emperor,
            Self::Archenemy(_) => GameType::Archenemy,
            Self::HiddenTeams(_) => GameType::HiddenTeams,
        }
    }
}

/// Which deck formats allow the table to use copies of a single deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SameDeck {
    /// Any deck otherwise allowed at the table.
    Any,
    /// A constructed Giant team cannot duplicate nonbasic cards.
    CommanderOnly,
}

/// Compatibility for the create sheet and the preset validator. This
/// describes the rules of the type, independently of host availability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameTypeRules {
    /// Permitted numbers of chairs.
    pub seats: RangeInclusive<usize>,
    /// The five starting basic lands.
    pub five_lands: bool,
    /// One shared planar deck.
    pub planechase: bool,
    /// Which decks may be shared.
    pub same_deck: SameDeck,
    /// Whether a player may bring commanders.
    pub commander: bool,
}

impl GameType {
    /// All the rows of the rules table. Labels belong to the client.
    pub const ALL: [Self; 9] = [
        Self::Duel,
        Self::FreeForAll,
        Self::Teams,
        Self::TwoHeadedGiant,
        Self::Star,
        Self::Traitor,
        Self::HiddenTeams,
        Self::Emperor,
        Self::Archenemy,
    ];

    /// Resolve old rooms and presets without changing how they are written.
    /// An explicit type always wins here, so a conflict can be refused.
    #[must_use]
    pub const fn resolve(
        chairs: usize,
        has_teams: bool,
        two_headed_giant: bool,
        special: Option<&SpecialGameType>,
    ) -> Self {
        if let Some(special) = special {
            special.kind()
        } else if two_headed_giant {
            Self::TwoHeadedGiant
        } else if has_teams {
            Self::Teams
        } else if chairs == 2 {
            Self::Duel
        } else {
            Self::FreeForAll
        }
    }

    /// The seat and combination rules for this type.
    #[must_use]
    pub const fn rules(self) -> GameTypeRules {
        use SameDeck::Any;
        let (seats, planechase, same_deck, commander) = match self {
            Self::Duel => (2..=2, true, Any, true),
            Self::FreeForAll => (3..=8, true, Any, true),
            Self::Teams | Self::HiddenTeams => (2..=8, true, Any, true),
            Self::TwoHeadedGiant => (4..=4, true, Any, true),
            Self::Star => (5..=5, true, Any, true),
            Self::Traitor => (4..=8, true, Any, true),
            Self::Emperor => (6..=6, true, Any, true),
            Self::Archenemy => (3..=4, true, Any, true),
        };
        GameTypeRules {
            seats,
            five_lands: true,
            planechase,
            same_deck,
            commander,
        }
    }

    /// The numbers of seats the client may offer.
    #[must_use]
    pub const fn seat_bounds(self) -> RangeInclusive<usize> {
        self.rules().seats
    }

    /// Chair assignments for a new table. Never resize an existing room here.
    #[must_use]
    pub fn initial_teams(self, chairs: usize) -> Option<Vec<Option<u8>>> {
        if !self.seat_bounds().contains(&chairs) {
            return None;
        }
        let mut teams = vec![None; chairs];
        if matches!(self, Self::Teams | Self::TwoHeadedGiant | Self::Emperor) {
            let (left, right) = teams.split_at_mut(chairs.div_ceil(2));
            left.fill(Some(1));
            right.fill(Some(2));
        }
        Some(teams)
    }

    /// Whether the selected modes are known and may be combined with this type.
    #[must_use]
    pub fn compatible_modes(self, modes: &TableModes) -> bool {
        let rules = self.rules();
        (!modes.five_lands || rules.five_lands)
            && (modes.planechase.is_none() || rules.planechase)
            && modes.is_valid()
    }

    /// Whether a host can admit players to this type on this build.
    #[must_use]
    pub const fn hosted(self) -> bool {
        matches!(
            self,
            Self::Duel
                | Self::FreeForAll
                | Self::Teams
                | Self::TwoHeadedGiant
                | Self::Star
                | Self::Traitor
                | Self::HiddenTeams
                | Self::Emperor
                | Self::Archenemy
        )
    }

    /// Guard both room edits and hosts that receive a complete preset.
    /// # Errors
    /// This build has no seat protocol for the requested type.
    pub fn check_hosted(special: Option<&SpecialGameType>) -> Result<(), &'static str> {
        if special.is_some_and(|s| !s.kind().hosted()) {
            return Err("this host does not support that game type");
        }
        Ok(())
    }

    fn validate_combination(
        self,
        chairs: usize,
        has_teams: bool,
        giant: bool,
        modes: &TableModes,
    ) -> Result<(), PresetError> {
        if !self.seat_bounds().contains(&chairs) {
            return Err(PresetError::GameTypeSeats(self));
        }
        if (has_teams && !matches!(self, Self::Teams | Self::TwoHeadedGiant | Self::Emperor))
            || giant != (self == Self::TwoHeadedGiant)
        {
            return Err(PresetError::GameTypeConflict);
        }
        if !self.compatible_modes(modes) {
            return Err(if modes.is_valid() {
                PresetError::GameTypeConflict
            } else {
                PresetError::Modes
            });
        }
        Ok(())
    }

    /// Check chair count, public team assignments and switches before dealing.
    /// # Errors
    /// The proposed layout or modes cannot be used with this type.
    pub fn validate_room(
        setup: &RoomSetup,
        chairs: usize,
        has_teams: bool,
    ) -> Result<Self, PresetError> {
        let giant = setup.two_headed_giant;
        let kind = Self::resolve(chairs, has_teams, giant, setup.game_type.as_ref());
        kind.validate_combination(chairs, has_teams, giant, &setup.modes)?;
        if setup
            .game_type
            .as_ref()
            .is_some_and(SpecialGameType::limits_range)
            && (setup.modes.planechase.is_some()
                || setup
                    .loop_policy
                    .is_some_and(|p| p != super::LoopPolicy::CompRulesDraw))
        {
            return Err(PresetError::GameTypeConflict);
        }
        if let Some(SpecialGameType::HiddenTeams(settings)) = &setup.game_type
            && !settings.valid_for(chairs)
        {
            return Err(PresetError::GameTypeConflict);
        }
        if let Some(SpecialGameType::Archenemy(settings)) = &setup.game_type
            && !settings.valid(chairs)
        {
            return Err(PresetError::GameTypeConflict);
        }
        if let Some(SpecialGameType::Traitor(settings)) = &setup.game_type
            && !settings.valid()
        {
            return Err(PresetError::GameTypeConflict);
        }
        Ok(kind)
    }

    /// Derive the type from the seats and validate the rules the engine will play.
    /// # Errors
    /// An unsupported type or a conflict with another set of rules.
    pub fn validate_seats(preset: &GamePreset) -> Result<Self, PresetError> {
        let house = &preset.house_rules;
        let chairs = preset.seats.len();
        if chairs < 2 {
            return Err(PresetError::TooFewSeats);
        }
        if chairs > 8 {
            return Err(PresetError::TooManySeats);
        }
        let teams = preset.seats.iter().any(|seat| seat.team.is_some());
        let giant = house.two_headed_giant;
        let kind = Self::resolve(chairs, teams, giant, house.game_type.as_ref());
        if let Some(special) = &house.game_type {
            if let SpecialGameType::Archenemy(settings) = special
                && !settings.valid(chairs)
            {
                return Err(PresetError::GameTypeConflict);
            }
            if !kind.hosted() {
                return Err(PresetError::UnsupportedGameType);
            }
            if let SpecialGameType::HiddenTeams(settings) = special
                && !settings.valid_for(chairs)
            {
                return Err(PresetError::GameTypeConflict);
            }
            if special.limits_range()
                && (house.modes.planechase.is_some()
                    || house.loop_policy != super::LoopPolicy::CompRulesDraw)
            {
                return Err(PresetError::GameTypeConflict);
            }
            if kind == Self::Emperor
                && teams
                && preset
                    .seats
                    .iter()
                    .enumerate()
                    .any(|(i, seat)| seat.team != Some(if i < 3 { 1 } else { 2 }))
            {
                return Err(PresetError::GameTypeConflict);
            }
            if let SpecialGameType::Traitor(settings) = special
                && !settings.valid()
            {
                return Err(PresetError::GameTypeConflict);
            }
            if house.ranked_duel
                || house.rule_pack.is_some()
                || house.challenge_policy_seed.is_some()
                || house.scenario.is_some()
                || house.starting_player.is_some()
                || !house.adventure.is_empty()
                || !house.supplies.is_empty()
                || !preset.modifiers.is_empty()
                || (preset.format == FormatId::Custom && kind != Self::Archenemy)
                || (!kind.rules().commander
                    && (preset.format == FormatId::Commander
                        || preset.seats.iter().any(|s| !s.commanders.is_empty())))
            {
                return Err(PresetError::GameTypeConflict);
            }
        }
        if kind == Self::TwoHeadedGiant
            && (!super::two_headed_giant_teams(preset.seats.iter().map(|s| s.team))
                || preset.seats.iter().any(|s| {
                    s.starting_life
                        .is_some_and(|life| life != preset.default_starting_life())
                }))
        {
            return Err(PresetError::GiantTeams);
        }
        kind.validate_combination(chairs, teams, giant, &house.modes)?;
        // A teamless seat stands alone. A table has only one side exactly
        // when every chair is assigned to the same team.
        if let Some(team) = preset.seats[0].team
            && preset.seats.iter().all(|s| s.team == Some(team))
        {
            return Err(PresetError::OneSideOnly(team));
        }
        Ok(kind)
    }
}

/// The two original opponents of a Star seat, even after a departure.
/// A seat outside the circle has no opponents.
#[must_use]
pub fn star_enemies(seat: PlayerId) -> SeatSet {
    let i = seat.get();
    if i >= 5 {
        return SeatSet::new();
    }
    [PlayerId::new((i + 2) % 5), PlayerId::new((i + 3) % 5)]
        .into_iter()
        .collect()
}
