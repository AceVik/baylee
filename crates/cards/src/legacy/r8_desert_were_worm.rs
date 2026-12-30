//! Desert Were-Worm before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTED1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::MOUNTAIN),
    Filter::ControlledByYou,
]);

static UNTAP_ALL2: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Attacking]);

card!(
    index = index::DESERT_WERE_WORM,
    oracle_id = "81c2913f-42b7-4cfa-adc0-b3416fbe2ec6",
    scryfall_id = "fc12c22a-11ff-4fb0-bc42-dd8490b8efb7",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Desert Were-Worm",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON, subtypes::creature::WURM],
        power = Some(0),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPTPerCount {
                filter: &COUNTED1,
                p: 2,
                t: 0
            }
        ),
        triggered!(
            Trigger::FirstAttackWithTotalPower(12),
            &[
                Effect::UntapAll {
                    filter: &UNTAP_ALL2
                },
                Effect::AdditionalCombatPhase {
                    followed_by_main_phase: false
                }
            ]
        ),
    ],
);
