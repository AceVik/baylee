//! Lurking Jackals — {B} — Enchantment
//! Oracle: When an opponent has 10 or less life, if this permanent is an enchantment, it becomes a 3/2 Jackal creature.
//! Set: UDS #62 — Urza's Destiny | Scryfall ID: 97d082d8-f401-47ad-845c-77776ee647ba | Oracle ID: e9e5e17a-95fc-41b7-af4f-aec4802960a0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LURKING_JACKALS,
    oracle_id = "e9e5e17a-95fc-41b7-af4f-aec4802960a0",
    scryfall_id = "97d082d8-f401-47ad-845c-77776ee647ba",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lurking Jackals",
        mana_cost = mana!("{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::State(&Condition::OpponentLifeAtMost(10)),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::BecomeType {
                    types: TypeSet::CREATURE,
                    subtype: subtypes::creature::JACKAL,
                },
                Duration::Indefinitely
            ),
            Effect::continuous(&Filter::This, Modifier::SetPT(3, 2), Duration::Indefinitely)
        ],
        condition = Some(Condition::SourceMatches(&Filter::ENCHANTMENT))
    ),],
);
