//! Cards that come onto the battlefield face down
//! ([`super::Effect::PutFaceDown`]).
use super::{Amount, DefinedObjects, FaceDownSpec, PlayerRel};

/// What a card put onto the battlefield face down is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceDownAs {
    /// Manifested (CR 701.40a): a 2/2 creature, turned up for its mana cost
    /// if it is a creature card.
    Manifested,
    /// Cloaked (CR 701.58a): manifested, with ward {2}.
    Cloaked,
    /// Neither: these characteristics and nothing else (CR 708.2a). Only the
    /// card's own morph or disguise turns it up.
    Plain(FaceDownSpec),
}

/// Which cards [`super::Effect::PutFaceDown`] puts there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceDownCards {
    /// "The top two cards of that player's library". Manifested or cloaked
    /// they go one at a time (CR 701.40e, 701.58e).
    Top {
        /// Whose.
        library: PlayerRel,
        /// How many; fewer when the library runs out.
        count: Amount,
    },
    /// What the lines before remember, each card where it is by now.
    Remembered,
    /// What an effect can name: the card that died, the ones just chosen.
    Of(DefinedObjects),
}
