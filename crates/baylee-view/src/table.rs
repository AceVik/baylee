//! Only public facts. The one private card belongs to the seat's view.
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_core::preset::{GameType, TraitorTable, star_enemies};
use serde::{Deserialize, Serialize};

/// CR 801 and 809. The chair number stays fixed when a player leaves.
/// Reach changes at turn boundaries. The neighbouring enemies can change
/// immediately. Neither depends on any player's hand or library.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct EmperorTable {
    /// Currently reachable seats, indexed by the observer's chair.
    pub reach: [SeatSet; 6],
    /// Adjacent opposing players within reach of each chair.
    pub adjacent: [SeatSet; 6],
    /// One opponent selected for the present combat.
    pub defender: Option<PlayerId>,
    /// Players who drew under CR 801.15–16.
    pub drawn: SeatSet,
}

impl EmperorTable {
    /// The emperor protected by the two flanking chairs.
    #[must_use]
    pub const fn emperor(seat: PlayerId) -> PlayerId {
        PlayerId::new(if seat.get() < 3 { 1 } else { 4 })
    }

    /// Directional range including the observer when still in the game.
    #[must_use]
    pub fn in_range(&self, observer: PlayerId, player: PlayerId) -> bool {
        self.reach
            .get(usize::from(observer.get()))
            .is_some_and(|s| s.contains(player))
    }
}

/// What everybody at a specialized table knows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct TableFacts {
    /// Ordinary games use their original roster.
    pub game_type: GameType,
    /// Face-up roles, truce and shared life in Traitor.
    pub roles: Option<TraitorTable>,
    /// Empty until a side wins. A draw has no winners.
    pub winners: SeatSet,
    /// The dealt Traitor, public at game end even after a draw or an early
    /// departure. This does not turn the card up during play or change sides.
    pub final_traitor: Option<PlayerId>,
    /// The ring and the current reach of each chair in Emperor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emperor: Option<EmperorTable>,
}

mod wire;

impl TableFacts {
    /// Every seat's card is public once the game ends.
    #[must_use]
    pub fn role(self, seat: PlayerId) -> Option<baylee_core::preset::Role> {
        let mut roles = self.roles?;
        roles.revealed = roles.revealed.or(self.final_traitor);
        roles.role(seat)
    }

    /// Rules opponents. A neutral seat in Star has no teammate privileges.
    #[must_use]
    pub fn opponents(self, a: PlayerId, b: PlayerId) -> bool {
        if self.game_type == GameType::Emperor {
            EmperorTable::emperor(a) != EmperorTable::emperor(b)
        } else if let Some(roles) = self.roles {
            roles.barons_side(a) != roles.barons_side(b)
        } else {
            star_enemies(a).contains(b)
        }
    }
}

// The positional base view predates these fields. A frame carries them
// once, beside that base, under the appended snapshot tag. JSON and the
// view fingerprint include them directly and omit absent values.
pub(crate) fn write<T: Serialize, S: serde::Serializer>(
    value: &T,
    out: S,
) -> Result<S::Ok, S::Error> {
    if out.is_human_readable() {
        value.serialize(out)
    } else {
        out.serialize_unit()
    }
}

pub(crate) fn read<'de, T: Default + Deserialize<'de>, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<T, D::Error> {
    if input.is_human_readable() {
        T::deserialize(input)
    } else {
        Ok(T::default())
    }
}
