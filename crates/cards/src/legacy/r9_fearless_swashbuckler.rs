//! Fearless Swashbuckler as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::PIRATE),
    Filter::Attacking,
]);

static COUNT2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
    Filter::Attacking,
]);

card!(
    index = index::FEARLESS_SWASHBUCKLER,
    oracle_id = "6a6cdb3e-c850-4b3c-bf4b-c53dd4eaf56e",
    scryfall_id = "0d86d66b-481f-44ec-86d8-6fc91b52ef38",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Fearless Swashbuckler",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FISH, subtypes::creature::PIRATE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::artifact::VEHICLE),
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        triggered!(
            Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
            &[
                Effect::draw(3),
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 2
                }
            ],
            condition = Some(Condition::TriggerOnly(&Condition::All(&[
                Condition::AmountCompare {
                    left: &Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::Battlefield
                    },
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1)
                },
                Condition::AmountCompare {
                    left: &Amount::CountOf {
                        filter: &COUNT2,
                        zone: ZoneSel::Battlefield
                    },
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1)
                }
            ])))
        ),
    ],
);
