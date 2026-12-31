//! Karvanista, Loyal Lupari // Lupari Shield before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTERS1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

static PUMP_ALL2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::KARVANISTA_LOYAL_LUPARI,
    oracle_id = "6c370299-9803-4cb5-97ba-c17831797b54",
    scryfall_id = "ca1cedd8-98d3-408f-8de8-fa682ab0227c",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Karvanista, Loyal Lupari",
            mana_cost = mana!("{4}{G}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[
                subtypes::creature::ALIEN,
                subtypes::creature::DOG,
                subtypes::creature::SOLDIER
            ],
            power = Some(5),
            toughness = Some(5),
            keywords = KeywordSet::VIGILANCE
                .union(KeywordSet::TRAMPLE)
                .union(KeywordSet::HASTE),
            abilities = &[triggered!(
                Trigger::Attacks(&Filter::This),
                &[Effect::AddCounterFilter {
                    filter: &COUNTERS1,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }]
            ),],
        ),
        face!(
            name = "Lupari Shield",
            mana_cost = mana!("{1}{G}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(&[Effect::PumpFilter {
                filter: &PUMP_ALL2,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::INDESTRUCTIBLE,
                duration: Duration::UntilYourNextTurn
            }]),],
            adventure = true,
        ),
    ],
);
