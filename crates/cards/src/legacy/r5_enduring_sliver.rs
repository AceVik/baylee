//! Enduring Sliver as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRANTED_ACTIVATED_1: AbilityDef = activated!(
    cost!("{2}", TapSelf),
    &[Effect::AddCounterSource {
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(1)
    }],
    timing = ActivationTiming::SorcerySpeed
);

card!(
    index = index::ENDURING_SLIVER,
    oracle_id = "f9726123-f87b-41bb-9b6f-6d2fbcf0eae2",
    scryfall_id = "6ed0f6a5-ed40-44fc-a5e1-3f8bb968d1d9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::OUTLAST,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Enduring Sliver",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        activated!(
            cost!("{2}", TapSelf),
            &[Effect::AddCounterSource {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SLIVER),
                Filter::ControlledByYou,
                Filter::Another
            ]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_1)
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SLIVER),
                Filter::ControlledByYou,
                Filter::Another
            ]),
            Modifier::AddKeyword(KeywordSet::OUTLAST)
        ),
    ],
);
