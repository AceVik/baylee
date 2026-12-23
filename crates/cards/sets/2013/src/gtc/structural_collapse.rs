//! Structural Collapse — {5}{R} — Sorcery
//! Oracle: Target player sacrifices an artifact and a land of their choice. Structural Collapse deals 2 damage to that player.
//! Set: GTC #107 — Gatecrash | Scryfall ID: d10da484-db67-4afc-90ef-6caf7d2e3a75 | Oracle ID: de97ec82-d09d-440e-8c7d-a3f0fb552418
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ARTIFACT_AND_LAND: GroupChoice = GroupChoice {
    players: PlayerRel::TargetPlayerOrController,
    you_choose: false,
    from_you: false,
    picks: &[
        GroupPick::one(&Filter::ARTIFACT),
        GroupPick::one(&Filter::LAND),
    ],
    falls_on: FallsOn::Chosen,
    fate: Fate::Sacrifice,
};

card!(
    index = index::STRUCTURAL_COLLAPSE,
    oracle_id = "de97ec82-d09d-440e-8c7d-a3f0fb552418",
    scryfall_id = "d10da484-db67-4afc-90ef-6caf7d2e3a75",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Structural Collapse",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::ChooseThenAllAtOnce(&ARTIFACT_AND_LAND),
            Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::AnyPlayer
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
