//! Final Punishment — {3}{B}{B} — Sorcery
//! Oracle: Target player loses life equal to the damage already dealt to that player this turn.
//! Set: 9ED #131 — Ninth Edition | Scryfall ID: 72df60bb-3309-43e0-ab4a-cec1390fc7cf | Oracle ID: 74344ca9-b057-4864-a374-3b399389765f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FINAL_PUNISHMENT,
    oracle_id = "74344ca9-b057-4864-a374-3b399389765f",
    scryfall_id = "72df60bb-3309-43e0-ab4a-cec1390fc7cf",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Final Punishment",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::LoseLife {
            amount: Amount::DamageThisTurn {
                to: DamageTo::Player(PlayerRel::TargetPlayerOrController),
                by: &Filter::Any,
                combat: None
            },
            target: PlayerRel::TargetPlayerOrController
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
