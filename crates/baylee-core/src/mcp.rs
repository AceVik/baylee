//! Public table settings and display choices for a paired game seat.
use crate::preset::{FormatId, RoomSetup, TableFormat};
use serde::{Deserialize, Serialize};

/// One seat's public place at the table, independent of account identity.
/// @openapi
/// @openapi rename `McpChair`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chair {
    /// One-based seat number, corresponding to the alias `Pn`.
    pub seat: u8,
    /// This chair's team, if teams are in use.
    pub team: Option<u8>,
    /// How much life this chair starts with after applying any override.
    pub starting_life: i32,
    /// Whether this is a house, MCP, other model, player, or open chair.
    pub controller: Controller,
}

/// The public kind of controller attached to a chair.
/// @openapi
/// @openapi rename `McpController`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Controller {
    /// A chair nobody has taken yet.
    Open,
    /// A player.
    Player,
    /// The built-in opponent.
    House,
    /// A delegated model using MCP.
    Mcp,
    /// Another kind of delegated model.
    Model,
}

/// How the seats at a casual table play against each other.
/// @openapi
/// @openapi rename `McpTableMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Two players, each playing for themselves.
    Duel,
    /// More than two players, each playing for themselves.
    FreeForAll,
    /// The table assigns two or more players to a common team.
    Teams,
}

/// Game settings visible in a casual waiting room.
/// @openapi
/// @openapi rename `McpTable`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// Whether the room runs over a gateway.
    pub online: bool,
    /// Whether deck and profile edits are still accepted.
    pub waiting: bool,
    /// Public rules, including format policy, life, mulligans and starting positions.
    pub preset: RoomSetup,
    /// Whether this table uses the host's format or supports mixed formats.
    pub format_policy: TableFormat,
    /// Duel, free-for-all or teams, calculated from the seating.
    pub mode: Mode,
    /// Resolved advertised deck format, where the table uses a named format.
    pub deck_format: Option<String>,
    /// Engine rules format after starting the game.
    pub engine_format: Option<FormatId>,
    /// Seconds available for one decision, or no deadline.
    pub decision_secs: Option<u32>,
    /// How long the online game holds a disconnected seat, or no deadline.
    pub reconnect_secs: Option<u32>,
    /// Official ban-list title, or `custom` for a host-defined list. Of
    /// several the first, and then every admitted format has its own.
    pub ban_list: Option<String>,
    /// The formats whose decks may play here, by key. Empty, the table goes
    /// by `format_policy`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admitted_formats: Vec<String>,
    /// Whether a deck that breaks its format or its ban list is turned away;
    /// else its seat is warned and plays.
    #[serde(default)]
    pub deck_rules_strict: bool,
    /// Players and teams in seat order, without account names or deck lists.
    pub seats: Vec<Chair>,
}

impl Mode {
    /// Infer the mode from the same team numbers the rules receive.
    #[must_use]
    pub fn from_seats(seats: &[Chair]) -> Self {
        if seats.iter().enumerate().any(|(at, seat)| {
            seat.team.is_some() && seats[..at].iter().any(|other| other.team == seat.team)
        }) {
            Self::Teams
        } else if seats.len() == 2 {
            Self::Duel
        } else {
            Self::FreeForAll
        }
    }
}

/// A small built-in icon shown beside a delegate's name.
/// @openapi
/// @openapi rename `McpIcon`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    /// Diamond.
    Diamond,
    /// Star.
    Star,
    /// Circle.
    Circle,
    /// Triangle.
    Triangle,
    /// Square.
    Square,
}

impl Icon {
    const fn glyph(self) -> char {
        match self {
            Self::Diamond => '◆',
            Self::Star => '★',
            Self::Circle => '●',
            Self::Triangle => '▲',
            Self::Square => '■',
        }
    }
}

/// Presentation for one MCP chair. The authority supplies its MCP marker.
/// @openapi
/// @openapi rename `McpProfile`
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// A short display name. Omit it for the default seat name.
    pub name: Option<String>,
    /// A built-in icon. Omit it for a text-only seat name.
    pub icon: Option<Icon>,
}

impl Profile {
    /// The display name rules shared by the desktop and gateway.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.name.as_deref().is_none_or(|name| {
            !name.is_empty()
                && name.len() <= 24
                && name.trim() == name
                && name.bytes().any(|byte| byte.is_ascii_alphanumeric())
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b" _-.".contains(&byte))
        })
    }

    /// Show the authority's original seat label with this profile.
    #[must_use]
    pub fn display(&self, marker: &str) -> String {
        let mut label = marker.to_owned();
        if let Some(icon) = self.icon {
            label.push(' ');
            label.push(icon.glyph());
        }
        if let Some(name) = &self.name {
            label.push(' ');
            label.push_str(name);
        }
        label
    }
}
