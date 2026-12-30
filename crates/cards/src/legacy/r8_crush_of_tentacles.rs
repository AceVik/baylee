//! Crush of Tentacles before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::CRUSH_OF_TENTACLES,
    oracle_id = "4ede153c-89cb-4121-bf23-a1d213d6f238",
    scryfall_id = "be1434e1-a0d6-4028-918b-1e2d17d3a227",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Crush of Tentacles",
        mana_cost = mana!("{4}{U}{U}"),
        types = TypeSet::SORCERY,
        alternative_costs = &[AlternativeCost::surge(cost!("{3}{U}{U}"))],
    ),],
    abilities = &[spell!(&[
        Effect::ReturnAllToHand {
            filter: &Filter::NONLAND,
            opponents_only: false
        },
        Effect::IfCondition {
            condition: Condition::Surge,
            then: &[Effect::CreateToken {
                token: &generated_tokens::OCTOPUS_8_8_BLUE
            }],
            otherwise: &[]
        }
    ]),],
);
