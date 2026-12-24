//! Conservative printed land supply in the residual main deck. Each
//! physical copy offers at most one unit, even if it has several colours.
//! Unmodelled sources remain unknown. No hand, turn or game state here.
use super::{CardIndex, card};
use baylee_cards::{
    dsl::{AbilityDef, Amount, Effect, ManaDistribution, ManaSource, mana_ability},
    produces::produces,
};
use baylee_core::types::TypeSet;

mod coverage;
#[cfg(test)]
mod draws;
mod menus;
mod retained;
#[cfg(test)]
mod shortage;

pub(super) use coverage::Coverage;
pub(super) use retained::capacities;
#[cfg(test)]
pub(super) use retained::commanders::{FirstCast, leaders, leaders_extended};
#[cfg(test)]
pub(super) use retained::windows::{Window, list::List as DrawList};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Source(u8);

fn simple_tap(ability: &AbilityDef) -> bool {
    let AbilityDef::Activated { effects, .. } = ability else {
        return false;
    };
    // Full comparison to the DSL's plain tap excludes extra costs,
    // activation limits, targets, timing restrictions and other zones.
    *ability == mana_ability!(*effects)
        && matches!(
            *effects,
            [Effect::AddMana {
                source: ManaSource::Fixed(_)
                    | ManaSource::Choice(_)
                    | ManaSource::IntrinsicBasicLandTypes,
                amount: Amount::Fixed(1),
                distribution: ManaDistribution::OneColor,
                restriction: None,
            }]
        )
}

fn source(id: CardIndex) -> Option<Source> {
    let def = card(id)?;
    let [face] = def.faces else {
        return None;
    };
    if !def.is_fully_read() || face.types != TypeSet::LAND || !face.enter_modifiers.is_empty() {
        return None;
    }
    let [ability] = def.abilities_for_face(0) else {
        return None;
    };
    if !simple_tap(ability) {
        return None;
    }
    // Only after checking the ability: reuse the catalog's intrinsic
    // basic land types and the pool's canonical WUBRGC ordering.
    let mut mask = 0;
    for letter in produces(def).bytes() {
        mask |= 1 << b"WUBRGC".iter().position(|&x| x == letter)?;
    }
    (mask != 0).then_some(Source(mask))
}

#[test]
fn copies_stay_separate_and_duals_keep_one_choice() {
    use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP, TUNDRA, WASTES};
    let copies = [
        PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST, WASTES, TUNDRA, TUNDRA,
    ];
    assert_eq!(
        copies.map(source),
        [1, 2, 4, 8, 16, 32, 3, 3].map(|bits| Some(Source(bits)))
    );
}

#[test]
fn tapped_dynamic_conditional_and_nonland_sources_stay_unknown() {
    use baylee_core::generated::index::{
        ANCIENT_TOMB, AZORIUS_GUILDGATE, BIRDS_OF_PARADISE, CAVERN_OF_SOULS, COMMAND_TOWER,
        GLOOMLAKE_VERGE, TEMPLE_OF_THE_FALSE_GOD,
    };
    for id in [
        AZORIUS_GUILDGATE,
        GLOOMLAKE_VERGE,
        COMMAND_TOWER,
        TEMPLE_OF_THE_FALSE_GOD,
        ANCIENT_TOMB,
        CAVERN_OF_SOULS,
        BIRDS_OF_PARADISE,
    ] {
        let def = card(id).unwrap();
        assert_eq!(source(id), None, "{}", def.faces[0].name);
    }
}

#[test]
fn only_a_single_unrestricted_activation_yields_one_unit() {
    use baylee_cards::dsl::{ActivationLimit, Cost};
    use baylee_core::mana::ManaColor;
    const ONE: &[Effect] = &[Effect::mana(ManaColor::Blue, 1)];
    const TWO: &[Effect] = &[Effect::mana(ManaColor::Blue, 2)];
    const CHOICE: &[Effect] = &[Effect::mana_choice(&[ManaColor::Blue, ManaColor::Red])];
    assert!(simple_tap(&mana_ability!(ONE)));
    assert!(simple_tap(&mana_ability!(CHOICE)));
    assert!(!simple_tap(&mana_ability!(TWO)));
    assert!(!simple_tap(&mana_ability!(
        Cost::TAP,
        ONE,
        limit = ActivationLimit::Exhaust
    )));
}
