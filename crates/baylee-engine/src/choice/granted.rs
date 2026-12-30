//! Public, structured offers for effect-granted special actions.
use baylee_cards_dsl::{SpecialActionCost, SpecialActionTiming};
use baylee_core::ids::{AbilityRef, DamageSourceRef, GrantedActionId, TargetRef};
use baylee_core::mana::ManaColor;

/// The immediate result, with every recipient already bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GrantedActionKind {
    /// Cancel this one life-loss obligation before its player's next draw step.
    CancelDelayedLifeLoss {
        /// Life loss canceled by this one payment.
        amount: u32,
    },
    /// Add mana without using the stack.
    AddMana {
        /// Mana produced.
        color: ManaColor,
        /// Number of units.
        amount: u16,
    },
    /// Create a new finite shield on the exact original recipient.
    PreventNextDamage {
        /// Previously chosen recipient, never retargeted.
        target: TargetRef,
        /// Damage prevented by this use.
        amount: u32,
    },
    /// End the linked continuous-effect group on `target` (e.g. Licid revert, CR 116.2a).
    EndContinuousEffects {
        /// Battlefield incarnation whose continuous effects are ended.
        target: DamageSourceRef,
    },
    /// Roll the planar die (CR 901.9, CR 116.2i). Its cost is the generic
    /// mana for the rolls the player already took this turn.
    RollPlanarDie,
    /// Turn up the card and carry out this choice without using the stack.
    RevealTraitor {
        /// A nonland permanent or stack item, absent only on an empty menu.
        choice: Option<DamageSourceRef>,
        /// Counter a stack item instead of destroying a permanent.
        counter: bool,
    },
    /// The Baron has left. The already public Traitor may act once before passing.
    ForcedTraitor {
        /// A nonland permanent or stack item.
        choice: DamageSourceRef,
        /// Counter a stack item instead of destroying a permanent.
        counter: bool,
    },
}

impl GrantedActionKind {
    /// The same choice, whether turning up now or already forced up.
    #[must_use]
    pub const fn traitor_choice(self) -> Option<(Option<DamageSourceRef>, bool)> {
        match self {
            Self::RevealTraitor { choice, counter } => Some((choice, counter)),
            Self::ForcedTraitor { choice, counter } => Some((Some(choice), counter)),
            _ => None,
        }
    }
}

impl super::LegalActions {
    /// Passing this priority forfeits a public, one-use action.
    #[must_use]
    pub fn forced_traitor_action(&self) -> bool {
        self.granted_actions
            .iter()
            .any(|g| matches!(g.effect, GrantedActionKind::ForcedTraitor { .. }))
    }
}

/// One legal special action. Its ID is never reused after expiry.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct GrantedActionOffer {
    /// Identity to return, independent of vector order and object handles.
    pub id: GrantedActionId,
    /// Source incarnation that originally granted this action.
    pub source: DamageSourceRef,
    /// Printed rules provenance, even after that source has left.
    pub ability: Option<AbilityRef>,
    /// Timing permission; not an activated ability.
    pub timing: SpecialActionTiming,
    /// Explicit payment required on every use.
    pub cost: SpecialActionCost,
    /// Immediate result of a successful payment.
    pub effect: GrantedActionKind,
}
