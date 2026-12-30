//! Ouphe Vandals before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::ActivatedAbilityFrom(&Filter::ARTIFACT);

card!(
    index = index::OUPHE_VANDALS,
    oracle_id = "7bee3848-24e2-4e12-a341-a759214308c0",
    scryfall_id = "896e08f8-7608-4137-9a58-f6eda8f84313",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ouphe Vandals",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OUPHE, subtypes::creature::ROGUE],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{G}", SacrificeSelf),
        &[
            Effect::CounterTargetAbility,
            Effect::DestroyCounteredAbilitySource
        ],
        target = Some(TargetSpec::AbilityOnStack(&TARGET1))
    ),],
);
