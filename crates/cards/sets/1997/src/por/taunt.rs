//! Taunt — {U} — Sorcery
//! Oracle: During target player's next turn, creatures that player controls attack you if able.
//! Set: POR #71 — Portal | Scryfall ID: f4d87322-aba4-4187-9655-1da1f18615f8 | Oracle ID: 24cf7fad-233b-49fd-b2a1-a29e3e30041c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::ids::Defender;

card!(
    index = index::TAUNT,
    oracle_id = "24cf7fad-233b-49fd-b2a1-a29e3e30041c",
    scryfall_id = "f4d87322-aba4-4187-9655-1da1f18615f8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Taunt",
        mana_cost = mana!("{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::continuous(
            &Filter::And(&[Filter::CREATURE, Filter::ControlledByActivePlayer]),
            Modifier::MustAttackPlayer(PlayerRel::You),
            Duration::DuringNextTurnOf(PlayerRel::Chosen)
        )],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
