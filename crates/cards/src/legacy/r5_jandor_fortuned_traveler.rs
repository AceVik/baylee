//! Jandor, Fortuned Traveler as rules revision 5 holds it: it takes in objects
//! with the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRANTED_ACTIVATED_1: AbilityDef = saddle!(2);

static TRIGGER2: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Saddled, Filter::ControlledByYou]);

card!(
    index = index::JANDOR_FORTUNED_TRAVELER,
    oracle_id = "8c05de43-6f9e-46c1-bc01-551a7fc570d0",
    scryfall_id = "05c31120-7d4a-42d9-adad-53970fdf566e",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Jandor, Fortuned Traveler",
        mana_cost = mana!("{1}{R}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CITIZEN],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::Or(&[
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::BEAST),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::CAMEL),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::HORSE),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::ELEPHANT),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::WOLF),
                    Filter::ControlledByYou
                ])
            ]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_1)
        ),
        static_ability!(
            Filter::Or(&[
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::BEAST),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::CAMEL),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::HORSE),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::ELEPHANT),
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::WOLF),
                    Filter::ControlledByYou
                ])
            ]),
            Modifier::AddSubtype(subtypes::creature::MOUNT)
        ),
        triggered!(
            Trigger::Attacks(&TRIGGER2),
            &[
                Effect::PumpFilter {
                    filter: &Filter::Reference,
                    controlled_by: None,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::draw(1),
                Effect::CreateToken {
                    token: &generated_tokens::FOOD
                }
            ]
        ),
    ],
);
