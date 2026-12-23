//! Cleaver Skaab — {3}{U} — Creature — Zombie Horror
//! Oracle: {3}, {T}, Sacrifice another Zombie: Create two tokens that are copies of the sacrificed creature.
//! Set: MIC #11 — Midnight Hunt Commander | Scryfall ID: 30498d6c-29e2-4d05-a5bc-e2e623c5704d | Oracle ID: 9fa66e03-7b20-43f6-8c53-1ce18169c382
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_ZOMBIE: Filter = Filter::And(&[
    Filter::HasSubtype(creature::ZOMBIE),
    Filter::ControlledByYou,
    Filter::Another,
]);

card!(
    index = index::CLEAVER_SKAAB,
    oracle_id = "9fa66e03-7b20-43f6-8c53-1ce18169c382",
    scryfall_id = "30498d6c-29e2-4d05-a5bc-e2e623c5704d",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cleaver Skaab",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::HORROR],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[activated!(
        cost!("{3}", TapSelf, Sacrifice(&ANOTHER_ZOMBIE)),
        &[Effect::RememberCost {
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::CreateTokenCopyOfDeparted {
                    amount: Amount::Fixed(2),
                    mods: &[]
                }]
            }]
        }]
    ),],
);
