//! Escaped Shapeshifter — {3}{U}{U} — Creature — Shapeshifter
//! Oracle: As long as an opponent controls a creature with flying not named Escaped Shapeshifter, this creature has flying. The same is true for first strike, trample, and protection from any color.
//! Set: TMP #62 — Tempest | Scryfall ID: e0171d4f-c871-4a7f-821a-82b7f401e9ca | Oracle ID: 17f2342b-4dd8-445a-a7c1-4a15a5688294
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHERS: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByOpponent,
    Filter::Not(&Filter::Named("Escaped Shapeshifter")),
]);
static SEEN_FLYING: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByOpponent,
    Filter::Not(&Filter::Named("Escaped Shapeshifter")),
    Filter::HasKeyword(KeywordSet::FLYING),
]);
static SEEN_FIRST_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByOpponent,
    Filter::Not(&Filter::Named("Escaped Shapeshifter")),
    Filter::HasKeyword(KeywordSet::FIRST_STRIKE),
]);
static SEEN_TRAMPLE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByOpponent,
    Filter::Not(&Filter::Named("Escaped Shapeshifter")),
    Filter::HasKeyword(KeywordSet::TRAMPLE),
]);

card!(
    index = index::ESCAPED_SHAPESHIFTER,
    oracle_id = "17f2342b-4dd8-445a-a7c1-4a15a5688294",
    scryfall_id = "e0171d4f-c871-4a7f-821a-82b7f401e9ca",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Escaped Shapeshifter",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &SEEN_FLYING,
                    zone: ZoneSel::Battlefield
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &SEEN_FIRST_STRIKE,
                    zone: ZoneSel::Battlefield
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &SEEN_TRAMPLE,
                    zone: ZoneSel::Battlefield
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::ProtectionBy(ProtectionBy::FromColorsOf(Donors::Permanents(&OTHERS)))
        ),
    ],
);
