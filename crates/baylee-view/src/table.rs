//! Only public facts. The one private card belongs to the seat's view.
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_core::preset::{GameType, TraitorTable, star_enemies};
use serde::{Deserialize, Serialize};

/// What everybody at a specialized table knows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TableFacts {
    /// Star or Traitor. Ordinary games use their original roster.
    pub game_type: GameType,
    /// Face-up roles, truce and shared life in Traitor.
    pub roles: Option<TraitorTable>,
    /// Empty until a side wins. A draw has no winners.
    pub winners: SeatSet,
    /// The dealt Traitor, public at game end even after a draw or an early
    /// departure. This does not turn the card up during play or change sides.
    pub final_traitor: Option<PlayerId>,
}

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
        if let Some(roles) = self.roles {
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
