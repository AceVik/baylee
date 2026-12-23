//! Firewake Sliver as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::HasSubtype(subtypes::creature::SLIVER);

static GRANTED_ACTIVATED_2: AbilityDef = activated!(
    cost!("{1}", SacrificeSelf),
    &[Effect::PumpTarget {
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn
    }],
    target = Some(TargetSpec::Object(&TARGET1))
);

card!(
    index = index::FIREWAKE_SLIVER,
    oracle_id = "b5a3c09d-e822-4e26-b569-7f5830a39e6a",
    scryfall_id = "f6201bcd-1009-4753-b7ac-5c25cc1a4d79",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Firewake Sliver",
        mana_cost = mana!("{1}{R}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SLIVER)
            ]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        static_ability!(
            Filter::HasSubtype(subtypes::creature::SLIVER),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_2)
        ),
    ],
);
