//! Tempt with Bunnies as rules revision 5 holds it: a player who may not draw is
//! asked too. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays with
//! the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::TEMPT_WITH_BUNNIES,
    oracle_id = "6874be51-623d-4eaf-a67a-2fcbb9a8ceca",
    scryfall_id = "34fb2206-241a-46c6-9f48-af72119ee8bd",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tempt with Bunnies",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::draw(1),
        Effect::CreateToken {
            token: &generated_tokens::RABBIT_1_1_WHITE
        },
        Effect::CaptureAffected {
            first: &[Effect::AskPlayers {
                players: PlayerRel::EachOpponent,
                needs: AskNeeds::Nothing
            }],
            then: &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::RememberedPlayer
                },
                Effect::CreateTokensFor {
                    player: PlayerRel::RememberedPlayer,
                    token: &generated_tokens::RABBIT_1_1_WHITE,
                    amount: Amount::Fixed(1)
                },
                Effect::DrawCards {
                    amount: Amount::Players(PlayerRel::RememberedPlayer)
                },
                Effect::CreateTokenN {
                    token: &generated_tokens::RABBIT_1_1_WHITE,
                    amount: Amount::Players(PlayerRel::RememberedPlayer)
                }
            ]
        }
    ]),],
);
