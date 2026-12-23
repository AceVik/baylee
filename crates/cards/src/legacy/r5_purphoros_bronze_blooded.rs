//! Purphoros, Bronze-Blooded as rules revision 5 holds it: "sacrifice it" was
//! done by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUT_FROM_HAND1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
    ]),
    Filter::And(&[Filter::CREATURE, Filter::ARTIFACT]),
]);

card!(
    index = index::PURPHOROS_BRONZE_BLOODED,
    oracle_id = "6728b9d0-d3ab-4ba3-af13-63cb83e0ed99",
    scryfall_id = "af3af5c4-0960-44a2-976e-abdf7803c436",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::INDESTRUCTIBLE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Purphoros, Bronze-Blooded",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOD],
        power = Some(7),
        toughness = Some(6),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::Not(&Condition::AmountAtLeast(
                Amount::Devotion {
                    who: PlayerRel::You,
                    colors: ColorSet::from_slice(&[Color::Red])
                },
                5
            )))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        activated!(
            cost!("{2}{R}"),
            &[Effect::CaptureAffected {
                first: &[Effect::PutFromHandOntoBattlefield {
                    tapped: false,
                    filter: &PUT_FROM_HAND1,
                    mana_value: None,
                    optional: true
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::RegisterDelayedTrigger {
                        when: DelayedTriggerWhen::AtStep {
                            step: DelayedStep::EndStep,
                            whose: None,
                            this_turn_only: false,
                            recurring: false
                        },
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::SacrificeEvent]
                    }]
                }]
            }]
        ),
    ],
);
