//! Love Song of Night and Day as rules revision 0 plays it.
//! "You and target opponent each draw" is two instructions, the controller
//! drawing first (fixed in revision 1: one instruction, the active player
//! first, CR 121.2c). A verbatim copy of the definition from before the fix,
//! so a record from before it replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LOVE_SONG_OF_NIGHT_AND_DAY,
    oracle_id = "9b87b4cd-4fb9-4bb3-b4c0-de1fcc6f44a2",
    scryfall_id = "1096cb83-a192-406a-9b95-d7cbb1a0df84",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::READ_AHEAD,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Love Song of Night and Day",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[
                Effect::draw(2),
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(2),
                    who: PlayerRel::Chosen
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
        chapter!(
            2,
            &[Effect::CreateToken {
                token: &generated_tokens::BIRD_1_1_WHITE_FLYING
            }]
        ),
        chapter!(
            3,
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2))
        ),
    ],
);
