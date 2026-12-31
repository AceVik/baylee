//! Head of the Hunt before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HEAD_OF_THE_HUNT,
    oracle_id = "0523e271-5e0b-4e4b-9eac-86f915d18952",
    scryfall_id = "3ffe34d4-72f4-4562-a948-8909b9321e59",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Head of the Hunt",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WOLF],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[AbilityDef::Replacement(
        ReplacementRule::ExileInsteadOfGraveyardWithRider {
            filter: &Filter::CREATURE,
            origin: Some(ZoneRef::Battlefield),
            owner: None,
            controller_lki: Some(PlayerRel::EachOpponent),
            damaged_by: DamagedByScope::Any,
            link_to_source: false,
            rider: GraveyardExileRider::CreateToken {
                token: &generated_tokens::WOLF_2_2_GREEN,
                count: 1
            }
        }
    ),],
);
