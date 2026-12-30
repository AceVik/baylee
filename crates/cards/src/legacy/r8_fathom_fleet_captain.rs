//! Fathom Fleet Captain before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::PIRATE),
    Filter::Another,
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
]);

card!(
    index = index::FATHOM_FLEET_CAPTAIN,
    oracle_id = "7bcf3090-95c6-4384-a857-9fe571e6da85",
    scryfall_id = "7374d12c-6a0a-457a-b7b8-5aaf3c11e009",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Fathom Fleet Captain",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::PIRATE],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PlayerMayPayThen {
            player: PlayerRel::You,
            mana: Amount::Fixed(2),
            effects: &[Effect::CreateToken {
                token: &generated_tokens::PIRATE_2_2_BLACK_MENACE
            }]
        }],
        condition = Some(Condition::BattlefieldCount(&CHECK1, 1))
    ),],
);
