//! Sower of Discord — {4}{B}{B} — Creature — Demon
//! Oracle: Flying
//! Oracle: As this creature enters, choose two players.
//! Oracle: Whenever damage is dealt to one of the chosen players, the other chosen player also loses that much life.
//! Set: CMM #187 — Commander Masters | Scryfall ID: f532301e-9005-4770-9e04-868f69f6becf | Oracle ID: c6aadaf0-eb47-4228-95e2-48e3ff7b6e2f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOWER_OF_DISCORD,
    oracle_id = "c6aadaf0-eb47-4228-95e2-48e3ff7b6e2f",
    scryfall_id = "f532301e-9005-4770-9e04-868f69f6becf",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sower of Discord",
        mana_cost = mana!("{4}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEMON],
        power = Some(6),
        toughness = Some(6),
        enter_modifiers = &[EnterModifier::ChooseTwoPlayers],
    ),],
    abilities = &[
        triggered!(
            Trigger::PlayerDealtDamage(PlayerRel::ChosenBySource),
            &[Effect::LoseLife {
                amount: Amount::EventAmount,
                target: PlayerRel::SecondChosenBySource
            }]
        ),
        triggered!(
            Trigger::PlayerDealtDamage(PlayerRel::SecondChosenBySource),
            &[Effect::LoseLife {
                amount: Amount::EventAmount,
                target: PlayerRel::ChosenBySource
            }]
        ),
    ],
);
