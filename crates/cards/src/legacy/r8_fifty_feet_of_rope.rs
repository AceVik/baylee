//! Fifty Feet of Rope before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WALL),
]);

card!(
    index = index::FIFTY_FEET_OF_ROPE,
    oracle_id = "66aa6905-86f9-4800-988d-ffebafd4a9dc",
    scryfall_id = "ba7ebe7b-732f-4245-a194-e087c3878f61",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Fifty Feet of Rope",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(
            Cost::TAP,
            &[Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::CANT_BLOCK,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
        activated!(
            cost!("{3}", TapSelf),
            &[Effect::SuppressUntap {
                target: TargetSpec::Object(&Filter::CREATURE),
                steps: 1
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
        activated!(
            cost!("{4}", TapSelf),
            &[Effect::VentureIntoTheDungeon],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
