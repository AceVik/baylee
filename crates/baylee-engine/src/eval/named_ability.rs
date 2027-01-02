//! "With cycling", "with flashback", "it has convoke": whether an object has
//! an ability a keyword names, as it is printed or because something gives it
//! (CR 702.1, 113.3).

use baylee_cards_dsl::{AbilityDef, Effect, FaceDef, KeywordSet, Modifier, NamedAbility};

use crate::object::{GameObject, Status};
use crate::state::{CardLookup, GameState};

/// Whether `obj` has the ability `named`.
pub(super) fn has(state: &GameState, obj: &GameObject, named: NamedAbility) -> bool {
    match named {
        // Typecycling is a cycling ability too (CR 702.29f).
        NamedAbility::Cycling => {
            obj.abilities(state.bases.as_ref())
                .iter()
                .any(AbilityDef::is_cycling)
                || crate::effects::granted_activated(state, obj.id)
                    .any(|granted| granted.definition.is_cycling())
        }
        NamedAbility::Flashback => {
            printed(state, obj, |face| face.flashback.is_some())
                || crate::casting::flashback_granted(state, obj.id)
        }
        // Disturb is printed on the front, and kept with the back it casts.
        NamedAbility::Disturb => {
            keeps_its_text(obj)
                && card(state, obj).is_some_and(|def| def.faces.iter().any(|face| face.disturb))
        }
        NamedAbility::Convoke => {
            printed(state, obj, |face| face.convoke)
                || obj.characteristics().keywords.contains(KeywordSet::CONVOKE)
        }
        NamedAbility::Cascade => {
            obj.abilities(state.bases.as_ref()).iter().any(
                |ability| matches!(ability, AbilityDef::Triggered { effects, .. } if **effects == [Effect::Cascade]),
            ) || state.effects.iter().any(|fx| {
                matches!(fx.modifier, Modifier::GrantCascade(n) if n > 0)
                    && crate::effects::applies_to(state, fx, obj)
            })
        }
        NamedAbility::Mutate => printed(state, obj, |face| face.mutate.is_some()),
    }
}

/// An object turned face down or without its abilities has none of them.
fn keeps_its_text(obj: &GameObject) -> bool {
    let now = obj.characteristics();
    !obj.status.contains(Status::FACE_DOWN) && !now.rules_text_lost && now.abilities_lost.is_none()
}

fn card<'a>(state: &'a GameState, obj: &GameObject) -> Option<&'a baylee_cards_dsl::CardDef> {
    state.bases.card(obj.printed_face()?.card())
}

fn printed(state: &GameState, obj: &GameObject, asks: impl Fn(&FaceDef) -> bool) -> bool {
    keeps_its_text(obj)
        && obj
            .printed_face()
            .zip(card(state, obj))
            .and_then(|(face, def)| def.faces.get(usize::from(face.face())))
            .is_some_and(asks)
}
