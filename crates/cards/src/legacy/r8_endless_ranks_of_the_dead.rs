//! Endless Ranks of the Dead before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
    Filter::ControlledByYou,
]);

card!(
    index = index::ENDLESS_RANKS_OF_THE_DEAD,
    oracle_id = "69d4ecac-4735-4667-bfc1-c8800b436d08",
    scryfall_id = "155ae16c-f32b-421d-a92a-bf13d9f32891",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Endless Ranks of the Dead",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::CreateTokenN {
            token: &generated_tokens::ZOMBIE_2_2_BLACK,
            amount: Amount::Half {
                base: &Amount::CountOf {
                    filter: &COUNT1,
                    zone: ZoneSel::Battlefield
                },
                round_up: false
            }
        }]
    ),],
);
