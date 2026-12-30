//! Emeria, the Sky Ruin as rules revision 8 holds it: The optional effect was
//! declined by choosing no target. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::land;

card!(
    index = index::EMERIA_THE_SKY_RUIN,
    oracle_id = "cc999cf2-c99b-4911-8c52-6cc4a99fcc7b",
    scryfall_id = "90f148e6-1a5e-46fc-9557-40c5c0038069",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Emeria, the Sky Ruin",
        types = TypeSet::LAND,
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    coverage = Coverage::Implemented,
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::White, 1)]),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[Effect::reanimate(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You
            ))],
            targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You,
            ))),
            condition = Some(Condition::ControlCount(
                &Filter::HasSubtype(land::PLAINS),
                7
            )),
        ),
    ],
);
