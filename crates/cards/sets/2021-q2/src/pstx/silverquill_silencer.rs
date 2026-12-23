//! Silverquill Silencer — {W}{B} — Creature — Human Cleric
//! Oracle: As this creature enters, choose a nonland card name.
//! Oracle: Whenever an opponent casts a spell with the chosen name, they lose 3 life and you draw a card.
//! Set: STX #234 — Strixhaven: School of Mages | Scryfall ID: 8bb60dcc-cb4a-414d-850f-c98efd872894 | Oracle ID: df9ab83c-850a-4be7-89cd-5122353081f6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_NAMED_SPELL: Filter =
    Filter::And(&[Filter::NamedBySource, Filter::ControlledByOpponent]);

card!(
    index = index::SILVERQUILL_SILENCER,
    oracle_id = "df9ab83c-850a-4be7-89cd-5122353081f6",
    scryfall_id = "8bb60dcc-cb4a-414d-850f-c98efd872894",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Silverquill Silencer",
        mana_cost = mana!("{W}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(2),
        enter_modifiers = &[EnterModifier::ChooseCardNameExcept(TypeSet::LAND)],
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&THEIR_NAMED_SPELL),
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(3),
                target: PlayerRel::EventPlayer
            },
            Effect::draw(1),
        ]
    ),],
);
