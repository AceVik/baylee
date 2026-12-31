//! Griffin Canyon before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::HasSubtype(subtypes::creature::GRIFFIN);

card!(
    index = index::GRIFFIN_CANYON,
    oracle_id = "ba642c8b-9ade-4501-8393-672fd53d4955",
    scryfall_id = "705d8194-3ad0-41b7-ae32-9c0cd8cd46b9",
    coverage = Coverage::Implemented,
    faces = &[face!(name = "Griffin Canyon", types = TypeSet::LAND,),],
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 1)]),
        activated!(
            Cost::TAP,
            &[
                Effect::UntapTarget,
                Effect::PumpTarget {
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }
            ],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
    ],
);
