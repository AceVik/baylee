//! Fateful Handoff — {3}{B} — Sorcery
//! Oracle: Draw cards equal to the mana value of target artifact or creature you control. An opponent gains control of that permanent.
//! Set: BRO #94 — The Brothers' War | Scryfall ID: 0bbed8f9-3615-428b-8d0d-18291c5a99be | Oracle ID: 1ecde43f-e418-437b-8b8f-efe120f96cb3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOURS: Filter = Filter::And(&[
    Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
    Filter::ControlledByYou,
]);

card!(
    index = index::FATEFUL_HANDOFF,
    oracle_id = "1ecde43f-e418-437b-8b8f-efe120f96cb3",
    scryfall_id = "0bbed8f9-3615-428b-8d0d-18291c5a99be",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fateful Handoff",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::DrawCards {
                amount: Amount::TargetCmc
            },
            Effect::ChoosePlayerFrom {
                among: PlayerRel::EachOpponent
            },
            Effect::GainControlEx {
                target: TargetSpec::Object(&YOURS),
                to: PlayerRel::Chosen,
                duration: Duration::Indefinitely,
                untap: false,
                haste_until_eot: false
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&YOURS)))
    ),],
);
