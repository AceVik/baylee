//! Fade from History — {2}{G}{G} — Sorcery
//! Oracle: Each player who controls an artifact or enchantment creates a 2/2 green Bear creature token. Then destroy all artifacts and enchantments.
//! Set: BRO #177 — The Brothers' War | Scryfall ID: 71f13f67-e852-4a6a-8f32-b16195e53ec3 | Oracle ID: 533767ca-7208-4c88-b160-375479b68285
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

const RELIC: Filter = Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::ENCHANTMENT));

static THEIR_RELIC: Filter = Filter::And(&[RELIC, Filter::ControlledBy(PlayerRel::EventPlayer)]);

card!(
    index = index::FADE_FROM_HISTORY,
    oracle_id = "533767ca-7208-4c88-b160-375479b68285",
    scryfall_id = "71f13f67-e852-4a6a-8f32-b16195e53ec3",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fade from History",
        mana_cost = mana!("{2}{G}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::ForEachPlayer {
            players: PlayerRel::EachPlayer,
            effects: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &THEIR_RELIC,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::CreateTokensFor {
                    player: PlayerRel::EventPlayer,
                    token: &generated_tokens::BEAR_2_2_GREEN,
                    amount: Amount::Fixed(1)
                }],
                otherwise: &[]
            }]
        },
        Effect::destroy_all(&RELIC)
    ]),],
);
