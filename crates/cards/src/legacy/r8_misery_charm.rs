//! Misery Charm before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::CLERIC),
]);

card!(
    index = index::MISERY_CHARM,
    oracle_id = "46aa8dca-2a7d-4bff-9323-5f6933ca95f2",
    scryfall_id = "2be66eaf-222b-4c40-a9fa-aad56b9218e0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Misery Charm",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[Effect::destroy(TargetSpec::Object(&TARGET1))],
                targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
            ),
            mode!(
                &[Effect::GraveyardToHand {
                    target: TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You)
                }],
                targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                    &TARGET1,
                    PlayerRel::You
                )))
            ),
            mode!(
                &[Effect::LoseLife {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::Chosen
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
            )
        ]
    },],
);
