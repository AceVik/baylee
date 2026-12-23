//! Wojek Apothecary — {2}{W}{W} — Creature — Human Cleric
//! Oracle: Radiance — {T}: Prevent the next 1 damage that would be dealt to target creature and each other creature that shares a color with it this turn.
//! Set: RAV #36 — Ravnica: City of Guilds | Scryfall ID: ef74fea5-2345-4ffd-8951-f420e17259e6 | Oracle ID: 23ea480c-99e3-4cbf-8d24-9ea92230f57b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static RADIANCE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Or(&[
        Filter::Reference,
        Filter::SharesAColorWith(&Filter::Reference),
    ]),
]);

card!(
    index = index::WOJEK_APOTHECARY,
    oracle_id = "23ea480c-99e3-4cbf-8d24-9ea92230f57b",
    scryfall_id = "ef74fea5-2345-4ffd-8951-f420e17259e6",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wojek Apothecary",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[Effect::ForEachMatching {
            filter: &RADIANCE,
            effects: &[Effect::PreventNextDamage {
                target: TargetSpec::EventObject,
                amount: Amount::Fixed(1)
            }]
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
