//! Jokulmorder — {4}{U}{U}{U} — Creature — Leviathan
//! Oracle: Trample
//! Oracle: This creature enters tapped.
//! Oracle: When this creature enters, sacrifice it unless you sacrifice five lands.
//! Oracle: This creature doesn't untap during your untap step.
//! Oracle: Whenever you play an Island, you may untap this creature.
//! Set: CSP #37 — Coldsnap | Scryfall ID: a8bd1c2f-dab8-4f22-9400-a0e45618757a | Oracle ID: fbf074b2-d650-43b2-b8b8-d7a778dfd27e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ISLANDS: Filter = Filter::HasSubtype(subtypes::land::ISLAND);

card!(
    index = index::JOKULMORDER,
    oracle_id = "fbf074b2-d650-43b2-b8b8-d7a778dfd27e",
    scryfall_id = "a8bd1c2f-dab8-4f22-9400-a0e45618757a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jokulmorder",
        mana_cost = mana!("{4}{U}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LEVIATHAN],
        power = Some(12),
        toughness = Some(12),
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::PlayerMaySacrificeNOr {
                player: PlayerRel::You,
                filter: &Filter::LAND,
                count: 5,
                effect: &Effect::SacrificeSelf,
            }]
        ),
        static_ability!(Filter::This, Modifier::DoesNotUntap),
        triggered!(
            Trigger::PlaysMatchingLand {
                who: PlayerRel::You,
                filter: &ISLANDS
            },
            &[Effect::MayDo {
                effects: &[Effect::UntapSelf]
            }]
        ),
    ],
);
