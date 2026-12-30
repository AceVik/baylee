//! Mortuary Mire as rules revision 8 holds it: The optional effect was declined
//! by choosing no target. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MORTUARY_MIRE,
    oracle_id = "1b3fb20a-e090-4286-9c03-6b71c27c45be",
    scryfall_id = "058f30e5-64a9-4d6b-b7a6-0fd95d460cae",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Mortuary Mire",
        types = TypeSet::LAND,
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::GraveyardToTop {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You,
            )))
        ),
        mana_ability!(&[Effect::mana(ManaColor::Black, 1)]),
    ],
);
