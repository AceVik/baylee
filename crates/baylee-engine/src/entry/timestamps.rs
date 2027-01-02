//! Whether the order several permanents enter in can matter to their static
//! abilities. That order is the order of their timestamps, which their
//! controller chooses (CR 613.7m), and it decides between two effects of one
//! layer as soon as one of them does more than add (CR 613.7).
use super::copy_clause;
use crate::state::GameState;
use baylee_cards_dsl::{AbilityDef, Filter, LAYERS, Layer, Modifier, StaticAbility, ZoneRef};
use baylee_core::ids::ObjectId;

/// Layers, one bit each.
type Layers = u16;

/// Where the static abilities of an arrival apply effects.
#[derive(Clone, Copy, Default)]
struct Reach {
    /// Every layer they apply in.
    applies: Layers,
    /// The layers where one of them does more than add, so that what was
    /// applied before it is lost or changed.
    decides: Layers,
}

impl Reach {
    const EVERYWHERE: Self = Self {
        applies: Layers::MAX,
        decides: Layers::MAX,
    };

    const fn and(self, other: Self) -> Self {
        Self {
            applies: self.applies | other.applies,
            decides: self.decides | other.decides,
        }
    }

    const fn meets(self, other: Self) -> bool {
        self.applies & other.decides != 0 || self.decides & other.applies != 0
    }
}

/// Whether the timestamps of two of these arrivals decide between their static
/// abilities. Two that only add to other permanents leave nothing to choose,
/// nor do two that each change only their own source.
pub(super) fn compete(state: &GameState, arrivals: impl Iterator<Item = ObjectId>) -> bool {
    let (mut wide, mut own) = (Reach::default(), Reach::default());
    for id in arrivals {
        let (others, itself) = reach(state, id);
        if others.meets(wide.and(own)) || itself.meets(wide) {
            return true;
        }
        wide = wide.and(others);
        own = own.and(itself);
    }
    false
}

/// What the arrival applies to other permanents, and what only to itself. One
/// that may enter as a copy may bring anything.
fn reach(state: &GameState, id: ObjectId) -> (Reach, Reach) {
    let (mut wide, mut own) = (Reach::default(), Reach::default());
    if copy_clause(state, id).is_some() {
        return (Reach::EVERYWHERE, own);
    }
    let Some(object) = state.object(id) else {
        return (wide, own);
    };
    for ability in &object.printed_abilities(state.bases.as_ref()) {
        let AbilityDef::Static(ability) = ability else {
            continue;
        };
        if ability.source_zone != ZoneRef::Battlefield {
            continue;
        }
        let itself = ability.filter == Filter::This;
        let part = if itself { &mut own } else { &mut wide };
        *part = part.and(layers_of(ability, itself));
    }
    (wide, own)
}

fn layers_of(ability: &StaticAbility, itself: bool) -> Reach {
    let mut reach = Reach::default();
    for layer in LAYERS {
        if ability.layer != layer
            && !crate::artifact_animation::continues_in(ability.modifier, layer)
        {
            continue;
        }
        let bit = 1 << layer as u32;
        match weight(ability.modifier, layer, itself) {
            Weight::None => {}
            Weight::Adds => reach.applies |= bit,
            Weight::Decides => {
                reach.applies |= bit;
                reach.decides |= bit;
            }
        }
    }
    reach
}

/// What the timestamp of an effect means in a layer.
enum Weight {
    /// Nothing: its place in the order is fixed, or it changes no
    /// characteristic.
    None,
    /// It only adds, so it can be exchanged with anything that adds.
    Adds,
    /// It replaces or takes away.
    Decides,
}

const fn weight(modifier: Modifier, layer: Layer, itself: bool) -> Weight {
    match layer {
        // Layer 3 also holds every rule that changes no characteristic.
        Layer::Text => match modifier {
            Modifier::SetName(_) => Weight::Decides,
            _ => Weight::None,
        },
        // A characteristic-defining ability comes first in its layer and
        // reaches its own source alone (CR 604.3, 613.3).
        Layer::PtCda => Weight::None,
        // Added types may be what another effect asks for, in a circle that
        // only the timestamps open (CR 613.8b).
        Layer::Type => match modifier {
            Modifier::AddType(_)
            | Modifier::AddSupertype(_)
            | Modifier::AddSubtype(_)
            | Modifier::AllCreatureTypes
            | Modifier::AllBasicLandTypes
            | Modifier::AllLandTypes
                if itself =>
            {
                Weight::None
            }
            _ => Weight::Decides,
        },
        Layer::Color => match modifier {
            Modifier::AddColor(_) => Weight::Adds,
            _ => Weight::Decides,
        },
        Layer::Ability => match modifier {
            Modifier::RemoveKeyword(_)
            | Modifier::LoseKeywords
            | Modifier::LoseAllLandwalk
            | Modifier::LoseAllBandsWithOther
            | Modifier::CantHaveKeywords(_)
            | Modifier::LoseAllAbilities
            | Modifier::LoseAbility(_)
            | Modifier::AnimateNoncreatureArtifactWithoutAbilitiesUntilEndOfTurnAfterDeparture => {
                Weight::Decides
            }
            _ => Weight::Adds,
        },
        Layer::PtModify | Layer::PtCounters | Layer::PtSwitch => Weight::Adds,
        Layer::Copy | Layer::Control | Layer::PtSet => Weight::Decides,
    }
}
