//! Sewer Nemesis — {3}{B} — Creature — Horror
//! Oracle: As this creature enters, choose a player.
//! Oracle: Sewer Nemesis's power and toughness are each equal to the number of cards in the chosen player's graveyard.
//! Oracle: Whenever the chosen player casts a spell, that player mills a card.
//! Set: CLB #771 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: cdb8d320-fecc-42c2-b9d8-a9f6dd44b36d | Oracle ID: c7f1a49a-cc22-432f-bf3e-50ba61982b87
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SEWER_NEMESIS,
    oracle_id = "c7f1a49a-cc22-432f-bf3e-50ba61982b87",
    scryfall_id = "cdb8d320-fecc-42c2-b9d8-a9f6dd44b36d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sewer Nemesis",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::ChooseAnyPlayer],
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::InGraveyards {
                    who: PlayerRel::ChosenBySource,
                    filter: &Filter::Any
                },
                toughness_plus: 0
            }
        ),
        triggered!(
            Trigger::SpellCast(&Filter::ControlledBy(PlayerRel::ChosenBySource)),
            &[Effect::Mill {
                amount: Amount::Fixed(1),
                target: PlayerRel::EventPlayer
            }]
        ),
    ],
);
