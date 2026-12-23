//! Rune-Tail, Kitsune Ascendant // Rune-Tail's Essence — {2}{W} — Legendary Creature — Fox Monk // Legendary Enchantment
//! Oracle: When you have 30 or more life, flip Rune-Tail.
//! Oracle: Prevent all damage that would be dealt to creatures you control.
//! Set: SOK #27 — Saviors of Kamigawa | Scryfall ID: 42ba0e13-d20f-47f9-9c86-2b0b13c39ada | Oracle ID: 710f1f8a-e5f7-4889-9f12-2611f42d5c73
//! Face: Rune-Tail, Kitsune Ascendant — {2}{W} — Legendary Creature — Fox Monk
//! Face: Rune-Tail's Essence —  — Legendary Enchantment
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THIRTY_LIFE: Condition = Condition::AmountAtLeast(Amount::LifeTotal(PlayerRel::You), 30);

card!(
    index = index::RUNE_TAIL_KITSUNE_ASCENDANT,
    oracle_id = "710f1f8a-e5f7-4889-9f12-2611f42d5c73",
    scryfall_id = "42ba0e13-d20f-47f9-9c86-2b0b13c39ada",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Rune-Tail, Kitsune Ascendant",
            mana_cost = mana!("{2}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::FOX, subtypes::creature::MONK],
            power = Some(2),
            toughness = Some(2),
            abilities = &[triggered!(
                Trigger::State(&THIRTY_LIFE),
                &[Effect::SetState {
                    subject: StateSubject::Source,
                    transition: StateTransition::Flip,
                    if_cant: &[]
                }]
            ),],
        ),
        face!(
            name = "Rune-Tail's Essence",
            types = TypeSet::ENCHANTMENT,
            supertypes = SupertypeSet::LEGENDARY,
            abilities = &[static_ability!(
                Filter::YOUR_CREATURE,
                Modifier::PreventDamageFrom(&Filter::Any)
            ),],
        ),
    ],
);
