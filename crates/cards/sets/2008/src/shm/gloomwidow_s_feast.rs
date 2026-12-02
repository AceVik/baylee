//! Gloomwidow's Feast — {3}{G} — Instant
//! Oracle: Destroy target creature with flying. If that creature was blue or black, create a 1/2 green Spider creature token with reach. (It can block creatures with flying.)
//! Set: SHM #118 — Shadowmoor | Scryfall ID: 59b989b4-692c-4ccb-a290-0ff00abacba9 | Oracle ID: 3ceae65e-938d-4e76-b3f6-7be70232549e
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]);

static REM_COND2: Filter = Filter::Or(&[
    Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
    Filter::HasColor(ColorSet::from_slice(&[Color::Black])),
]);

card!(
    index = index::GLOOMWIDOW_S_FEAST,
    oracle_id = "3ceae65e-938d-4e76-b3f6-7be70232549e",
    scryfall_id = "59b989b4-692c-4ccb-a290-0ff00abacba9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gloomwidow's Feast",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::RememberTargetsThen {
            then: &[
                Effect::destroy(TargetSpec::Object(&TARGET1)),
                Effect::ForEachRemembered {
                    filter: &REM_COND2,
                    effects: &[Effect::CreateToken {
                        token: &generated_tokens::SPIDER_1_2_GREEN_REACH
                    }]
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
