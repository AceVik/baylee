//! Currency Converter — {1} — Artifact
//! Oracle: Whenever you discard a card, you may exile that card from your graveyard.
//! Oracle: {2}, {T}: Draw a card, then discard a card.
//! Oracle: {T}: Put a card exiled with this artifact into its owner's graveyard. If it's a land card, create a Treasure token. If it's a nonland card, create a 2/2 black Rogue creature token.
//! Set: FRC #55 — Reality Fracture Commander | Scryfall ID: f91b18ef-ac8a-4d4c-9586-b101681d33e2 | Oracle ID: 981298e6-ddee-49c0-9377-f47f019b4138
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::CURRENCY_CONVERTER,
    oracle_id = "981298e6-ddee-49c0-9377-f47f019b4138",
    scryfall_id = "f91b18ef-ac8a-4d4c-9586-b101681d33e2",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Currency Converter",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::Discarded {
                who: PlayerRel::You,
                filter: &Filter::Any
            },
            &[Effect::IfCondition {
                condition: Condition::ObjectMatches {
                    what: &TargetSpec::EventObject,
                    filter: &Filter::InZone(ZoneRef::Graveyard)
                },
                then: &[Effect::MayDo {
                    effects: &[Effect::exile_linked(TargetSpec::EventObject)]
                }],
                otherwise: &[]
            }]
        ),
        activated!(
            cost!("{2}", TapSelf),
            &[
                Effect::draw(1),
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }
            ]
        ),
        activated!(
            cost!(TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Graveyard,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::EventObject,
                        filter: &Filter::LAND
                    },
                    then: &[Effect::CreateToken {
                        token: &generated_tokens::TREASURE
                    }],
                    otherwise: &[Effect::CreateToken {
                        token: &generated_tokens::ROGUE_2_2_BLACK
                    }]
                }],
                for_unchosen: &[]
            }]
        ),
    ],
);
