//! Sanctuary Lockdown before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::SANCTUARY_LOCKDOWN,
    oracle_id = "66793ddf-aca3-44cb-8742-4eee178f31c6",
    scryfall_id = "1387b7be-f69e-4919-9070-a89654c656f3",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sanctuary Lockdown",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::HUMAN),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!(
                "{2}",
                TapN {
                    filter: &COST1,
                    count: 2
                }
            ),
            &[Effect::TapTarget],
            target = Some(TargetSpec::Object(&Filter::OPPONENT_CREATURE))
        ),
    ],
);
