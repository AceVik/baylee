//! Glimmer Seeker as rules revision 8 holds it: Survival required the tapped
//! creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

static CHECK2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::GLIMMER),
    Filter::ControlledByYou,
]);

card!(
    index = index::GLIMMER_SEEKER,
    oracle_id = "cbb5526b-3aa1-43d9-acdb-bd230ce3fe63",
    scryfall_id = "7f06bbb1-0c7d-4803-9b35-8a2206803eed",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Glimmer Seeker",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::IfCondition {
            condition: Condition::ControlCount(&CHECK2, 1),
            then: &[Effect::draw(1)],
            otherwise: &[Effect::CreateToken {
                token: &generated_tokens::GLIMMER_ENCHANTMENT_1_1_WHITE
            }]
        }],
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
