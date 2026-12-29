//! Where a controller begins on each question of the engine.
//!
//! Every question is answered at the table by one of three means: the card
//! cursor, the question's own list that the directions walk, or the controls
//! that are drawn for it. The match names every [`Prompt`] and has no arm for
//! the rest, so a question the engine learns to ask has to be put somewhere
//! before this compiles.

use crate::interaction::Prompt;

/// Where the first press on a question lands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Begins {
    /// Nothing is asked of this seat.
    Nowhere,
    /// The card cursor points at cards and players, and Accept takes the one
    /// under it.
    Cards,
    /// The directions walk the question's own rows or count its number, and
    /// Send answers with what they stand on.
    Itself,
    /// The question is answered by one of its buttons: the ring stands on the
    /// first of them, and Accept presses it.
    Controls,
}

/// Where a controller begins on this question. Whether a card question stands
/// in the zone's sheet instead of on the table is the table's to know.
#[must_use]
pub const fn begins(prompt: &Prompt) -> Begins {
    match prompt {
        Prompt::Waiting { .. } | Prompt::Deciding { .. } | Prompt::GameOver => Begins::Nowhere,
        Prompt::Priority
        | Prompt::DeclareAttackers
        | Prompt::DeclareBlockers { .. }
        | Prompt::BottomCards { .. }
        | Prompt::Discard { .. }
        | Prompt::LegendRule
        | Prompt::ChooseCards { .. }
        | Prompt::ChooseTargets { .. }
        | Prompt::Reselect(_) => Begins::Cards,
        Prompt::TextReplacement { .. }
        | Prompt::ChooseManaAbility { .. }
        | Prompt::ChooseDamageSource { .. }
        | Prompt::ChooseDamageEffect { .. }
        | Prompt::AllocatePrevention { .. }
        | Prompt::ChooseSubtype { .. }
        | Prompt::ChooseCardName { .. }
        | Prompt::ChooseNumber { .. }
        | Prompt::PreventionShare { .. }
        | Prompt::ChoosePile { .. }
        | Prompt::Arrange { .. } => Begins::Itself,
        Prompt::Mulligan { .. }
        | Prompt::ChooseCardType { .. }
        | Prompt::ChooseCounterKind { .. }
        | Prompt::ChooseColor { .. }
        | Prompt::ChoosePlayer { .. }
        | Prompt::CastMode { .. }
        | Prompt::CostChoice
        | Prompt::LuckOffer { .. }
        | Prompt::FaceDownPile { .. }
        | Prompt::TakePile(_)
        | Prompt::ReplaceDestruction { .. }
        | Prompt::UnspentMana { .. }
        | Prompt::MayDoWithCounters { .. }
        | Prompt::MayPay { .. }
        | Prompt::AttackInstead
        | Prompt::ReturningCommander
        | Prompt::YesNo { .. } => Begins::Controls,
    }
}
