//! Dungeoneer's Pack before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::DUNGEONEER_S_PACK,
    oracle_id = "c66976d3-57f1-4c48-ada0-d74081f1699a",
    scryfall_id = "aa74e656-480a-4c1b-963d-1b207075c27f",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dungeoneer's Pack",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    abilities = &[activated!(
        cost!("{2}", TapSelf, SacrificeSelf),
        &[
            Effect::TakeInitiative(PlayerRel::You),
            Effect::gain_life(3),
            Effect::draw(1),
            Effect::CreateToken {
                token: &generated_tokens::TREASURE
            }
        ]
    ),],
);
