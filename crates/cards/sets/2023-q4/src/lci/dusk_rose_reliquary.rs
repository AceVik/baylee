//! Dusk Rose Reliquary — {W} — Artifact
//! Oracle: As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Oracle: Ward {2}
//! Oracle: When this artifact enters, exile target artifact or creature an opponent controls until this artifact leaves the battlefield.
//! Set: LCI #10 — The Lost Caverns of Ixalan | Scryfall ID: a5f231ef-4167-4b0a-b54c-a098b2eb2f6f | Oracle ID: dca7102e-c020-4fdc-9b59-f186e3e615a5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ARTIFACT_OR_CREATURE_OF_AN_OPPONENT: Filter =
    Filter::And(&[Filter::ARTIFACT_OR_CREATURE, Filter::ControlledByOpponent]);

card!(
    index = index::DUSK_ROSE_RELIQUARY,
    oracle_id = "dca7102e-c020-4fdc-9b59-f186e3e615a5",
    scryfall_id = "a5f231ef-4167-4b0a-b54c-a098b2eb2f6f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dusk Rose Reliquary",
        mana_cost = mana!("{W}"),
        types = TypeSet::ARTIFACT,
        mandatory_additional_costs = &[CostPart::Sacrifice(&Filter::ARTIFACT_OR_CREATURE)],
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 2 },
        triggered!(
            Trigger::ETB,
            &[Effect::exile_until(
                TargetSpec::Object(&ARTIFACT_OR_CREATURE_OF_AN_OPPONENT),
                ExileUntil::SourceLeavesBattlefield
            )],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &ARTIFACT_OR_CREATURE_OF_AN_OPPONENT
            )))
        ),
    ],
);
