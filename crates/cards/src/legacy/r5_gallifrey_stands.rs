//! Gallifrey Stands as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRAVE_TO_HAND1: Filter = Filter::HasSubtype(subtypes::creature::DOCTOR);

static PUT_FROM_HAND2: Filter = Filter::HasSubtype(subtypes::creature::DOCTOR);

static CHECK3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DOCTOR),
    Filter::ControlledByYou,
]);

card!(
    index = index::GALLIFREY_STANDS,
    oracle_id = "52680471-a407-418b-9e74-c32308322772",
    scryfall_id = "dd1f865e-759e-4303-81b5-74a558d270ec",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gallifrey Stands",
        mana_cost = mana!("{4}{W}{U}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::GraveyardAllToHand {
                filter: &GRAVE_TO_HAND1
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::PutFromHandOntoBattlefield {
                    tapped: false,
                    filter: &PUT_FROM_HAND2,
                    mana_value: None,
                    optional: true
                },
                Effect::IfCondition {
                    condition: Condition::ControlCount(&CHECK3, 13),
                    then: &[Effect::WinGame],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
