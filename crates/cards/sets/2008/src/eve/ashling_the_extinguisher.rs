//! Ashling, the Extinguisher — {2}{B}{B} — Legendary Creature — Elemental Shaman
//! Oracle: Whenever Ashling deals combat damage to a player, choose target creature that player controls. The player sacrifices that creature.
//! Set: EVE #33 — Eventide | Scryfall ID: 350580d8-45db-4428-a292-cc4802bf1e4d | Oracle ID: e89e102f-e3bc-4c16-bb27-09db83cec5ec
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ASHLING_THE_EXTINGUISHER,
    oracle_id = "e89e102f-e3bc-4c16-bb27-09db83cec5ec",
    scryfall_id = "350580d8-45db-4428-a292-cc4802bf1e4d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ashling, the Extinguisher",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SHAMAN],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::RememberTargetsThen {
            then: &[Effect::SacrificeAll {
                filter: &Filter::IsRemembered
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
            &Filter::CREATURE
        )))
    ),],
);
