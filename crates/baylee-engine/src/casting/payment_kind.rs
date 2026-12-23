//! What a payment is for, as far as mana that pays only for some kinds of
//! payments asks (`ManaUse::Only`, CR 106.6): "to cast an Equipment spell or
//! activate an equip ability", "to turn permanents face up".

use super::payment::{SpellForm, SpendFor};
use crate::mana_provenance::ManaProvenance;
use crate::object::GameObject;
use crate::state::{CardLookup, GameState};
use baylee_cards_dsl::{AbilityDef, ActivatedAbilityKind, PaymentKind};

/// The kinds one activated ability is of. An ability can be of several, and
/// most are of none.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct AbilityKinds(u16);

impl AbilityKinds {
    /// No ability at all: turning a permanent face up, whose price is
    /// determined and paid the way an activation's is.
    pub(crate) const TURNING_FACE_UP: Self = Self(1 << 15);

    pub(crate) fn of(ability: &AbilityDef) -> Self {
        Self(
            ActivatedAbilityKind::ALL
                .into_iter()
                .filter(|kind| kind.names(ability))
                .fold(0, |bits, kind| bits | Self::bit(kind)),
        )
    }

    const fn bit(kind: ActivatedAbilityKind) -> u16 {
        1 << kind as u16
    }

    const fn has(self, kind: ActivatedAbilityKind) -> bool {
        self.0 & Self::bit(kind) != 0
    }
}

/// A special action that costs mana and that a restriction names (CR 116.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaidAction {
    /// Turning a permanent face up (CR 116.2b).
    TurnFaceUp,
    /// Unlocking a door of a Room (CR 116.2m).
    UnlockDoor,
    /// Foretelling a card (CR 116.2h).
    Foretell,
}

impl SpendFor {
    /// The payment of the special action offered under `index`
    /// (`choice::is_special_action`), for the object `source`.
    pub(crate) fn special(source: baylee_core::ids::DamageSourceRef, index: u32) -> Self {
        if index == crate::choice::TURN_FACE_UP {
            Self::Special(source, PaidAction::TurnFaceUp)
        } else if crate::choice::door_to_unlock(index).is_some() {
            Self::Special(source, PaidAction::UnlockDoor)
        } else {
            Self::OtherFrom(source)
        }
    }

    /// Turning a permanent face up is a special action, not an ability
    /// (CR 116.2b), however its price is paid.
    pub(super) fn named(self, state: &GameState) -> Self {
        match self {
            // COMPAT(rules_revision 6): below it, a price with more than mana
            // or with an {X} was paid as an activated ability's.
            Self::AbilityOf(source, AbilityKinds::TURNING_FACE_UP) if state.rules_revision >= 6 => {
                state.source_identity(source).map_or(Self::Other, |source| {
                    Self::Special(source, PaidAction::TurnFaceUp)
                })
            }
            what => what,
        }
    }

    /// Whether this pays for an activated ability.
    pub(crate) const fn is_ability(self) -> bool {
        matches!(self, Self::Ability(_) | Self::AbilityOf(..))
    }
}

impl ManaProvenance {
    /// Whether this mana, which pays only for `kinds`, pays for `what`, whose
    /// spell or source is `object`.
    pub(super) fn admits_only(
        &self,
        state: &GameState,
        kinds: &[PaymentKind],
        what: SpendFor,
        object: Option<&GameObject>,
    ) -> bool {
        let Some(object) = object else {
            return false;
        };
        let source_matches = || {
            self.restriction
                .ability_filter
                .is_none_or(|filter| self.matches(filter, state, object, self.controller))
        };
        let special = |action: PaidAction| match what {
            SpendFor::Special(_, paid) => paid == action,
            _ => false,
        };
        let casts = !what.is_ability() && !what.is_other();
        kinds.iter().any(|kind| match kind {
            PaymentKind::MatchingSpell => {
                casts && self.matches(self.restriction.filter, state, object, self.controller)
            }
            PaymentKind::FaceDownSpell => matches!(
                what,
                SpendFor::SpellAs(_, SpellForm::Disguise)
                    | SpendFor::KickedSpell(_, _, Some(SpellForm::Disguise))
            ),
            PaymentKind::DisturbSpell => {
                casts
                    && object
                        .card
                        .and_then(|card| state.bases.card(card.index))
                        .and_then(|def| def.faces.get(usize::from(object.face_index)))
                        .is_some_and(|face| face.disturb)
            }
            PaymentKind::Ability(kind) => match what {
                SpendFor::AbilityOf(_, kinds) => kinds.has(*kind) && source_matches(),
                _ => false,
            },
            PaymentKind::TurningFaceUp => special(PaidAction::TurnFaceUp) && source_matches(),
            PaymentKind::UnlockingDoor => special(PaidAction::UnlockDoor) && source_matches(),
            PaymentKind::Foretelling => special(PaidAction::Foretell) && source_matches(),
        })
    }
}
