//! Eluge, the Shoreless Sea — {1}{U}{U}{U} — Legendary Creature — Elemental Fish
//! Oracle: Eluge's power and toughness are each equal to the number of Islands you control.
//! Oracle: Whenever Eluge enters or attacks, put a flood counter on target land. It's an Island in addition to its other types for as long as it has a flood counter on it.
//! Oracle: The first instant or sorcery spell you cast each turn costs {U} (or {1}) less to cast for each land you control with a flood counter on it.
//! Set: BLB #49 — Bloomburrow | Scryfall ID: 1f2bf6ba-cd1a-4382-9572-6dfbcf6ed0c6 | Oracle ID: 027989e7-20c4-4773-b6b4-20337cc5fe8c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::counters;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ISLANDS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::ISLAND),
    Filter::ControlledByYou,
]);
static FLOODED: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::HasCounter(counters::FLOOD),
]);
static FIRST_EACH_TURN: Filter = Filter::FirstMatchingSpellThisTurn(&Filter::INSTANT_OR_SORCERY);
static FLOOD: &[Effect] = &[
    Effect::AddCounter {
        kind: counters::FLOOD,
        amount: Amount::Fixed(1),
    },
    Effect::ModifyTargets {
        modifier: Modifier::AddSubtype(subtypes::land::ISLAND),
        duration: Duration::WhileCounterRemains(counters::FLOOD),
    },
];

card!(
    index = index::ELUGE_THE_SHORELESS_SEA,
    oracle_id = "027989e7-20c4-4773-b6b4-20337cc5fe8c",
    scryfall_id = "1f2bf6ba-cd1a-4382-9572-6dfbcf6ed0c6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Eluge, the Shoreless Sea",
        mana_cost = mana!("{1}{U}{U}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::FISH],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::YouControl(&ISLANDS),
                toughness_plus: 0
            }
        ),
        triggered!(
            Trigger::ETB,
            FLOOD,
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            FLOOD,
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
        ),
        static_ability!(
            Filter::This,
            Modifier::SpellsCostLessManaByAmount {
                who: PlayerRel::You,
                filter: &FIRST_EACH_TURN,
                unit: mana!("{U}"),
                colored_only: false,
                amount: &Amount::ControlledCount {
                    who: PlayerRel::You,
                    filter: &FLOODED
                }
            }
        ),
    ],
);
