//! Witch's Cottage as rules revision 8 holds it: The arrival condition was
//! checked again on resolution. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WITCH_S_COTTAGE,
    oracle_id = "6c8f276e-4e7b-4974-ab02-9356cc0ffb2b",
    scryfall_id = "b87891cd-b457-4dff-8d18-a7eaf6748fc6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Witch's Cottage",
        types = TypeSet::LAND,
        subtypes = &[subtypes::land::SWAMP],
        enter_modifiers = &[EnterModifier::TappedUnlessCount {
            filter: &Filter::And(&[
                Filter::HasSubtype(subtypes::land::SWAMP),
                Filter::ControlledByYou,
            ]),
            at_least: 3,
        }],
    ),],
    coverage = Coverage::Implemented,
    abilities = &[
        mana_ability!(&[Effect::intrinsic_mana()]),
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::GraveyardToTop {
                    target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                }],
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You,
            ))),
            condition = Some(Condition::SourceMatches(&Filter::Untapped)),
        ),
    ],
);
