//! Cards an instruction exiles face down (CR 406.3): which ones, and who may
//! look at them there.

use super::{Amount, DefinedObjects, PlayerRel};

/// The cards [`super::Effect::ExileFaceDown`] exiles.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum HiddenCards {
    /// "Exile the top seven cards of your library face down", "each player
    /// exiles the top card of their library face down".
    Top {
        /// Whose libraries.
        library: PlayerRel,
        /// How many cards of each.
        count: Amount,
    },
    /// "Exile all cards from your hand face down".
    Hand(PlayerRel),
    /// "… then exile a card from your hand face down": the card an earlier
    /// instruction of this resolution named, mostly
    /// [`DefinedObjects::Remembered`] after a choice that moved nothing.
    Defined(DefinedObjects),
}

/// Who may look at a card [`super::Effect::ExileFaceDown`] exiled. Whoever
/// was once allowed to look may go on looking until it leaves exile
/// (CR 406.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum HiddenSight {
    /// Nobody, its owner included, when the text says nothing about looking.
    Nobody,
    /// "You may look at that card for as long as it remains exiled": the
    /// player this instruction is given to.
    You,
    /// "You may look at cards exiled with this creature", an ability of the
    /// permanent itself: whoever controls it now, and each player who gains
    /// control of it later. Nobody when it has left already.
    ControllerOfThis,
}
