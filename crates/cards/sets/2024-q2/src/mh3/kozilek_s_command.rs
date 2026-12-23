//! Kozilek's Command — {X}{C}{C} — Kindred Instant — Eldrazi
//! Oracle: Choose two —
//! Oracle: • Target player creates X 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
//! Oracle: • Target player scries X, then draws a card.
//! Oracle: • Exile target creature with mana value X or less.
//! Oracle: • Exile up to X target cards from graveyards.
//! Set: MH3 #11 — Modern Horizons 3 | Scryfall ID: 92585587-cfdc-406a-9114-4f6dd8802c37 | Oracle ID: 2f2c549d-0293-4b9d-b9a8-ff392800f3a5
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_WITHIN_X: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMostX]);

card!(
    index = index::KOZILEK_S_COMMAND,
    oracle_id = "2f2c549d-0293-4b9d-b9a8-ff392800f3a5",
    scryfall_id = "92585587-cfdc-406a-9114-4f6dd8802c37",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kozilek's Command",
        mana_cost = mana!("{X}{C}{C}"),
        types = TypeSet::KINDRED.union(TypeSet::INSTANT),
        subtypes = &[subtypes::creature::ELDRAZI],
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::TWO,
        modes: &[
            mode!(
                &[Effect::CreateTokensFor {
                    player: PlayerRel::Chosen,
                    token: &generated_tokens::ELDRAZI_SPAWN_0_1,
                    amount: Amount::X
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
            ),
            mode!(
                &[
                    Effect::ScryFor {
                        player: PlayerRel::Chosen,
                        amount: Amount::X
                    },
                    Effect::DrawCardsFor {
                        amount: Amount::Fixed(1),
                        who: PlayerRel::Chosen
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
            ),
            mode!(
                &[Effect::exile(TargetSpec::Object(&CREATURE_WITHIN_X))],
                targets = Some(TargetReq::one(TargetSpec::Object(&CREATURE_WITHIN_X)))
            ),
            mode!(
                &[Effect::exile(TargetSpec::CardInGraveyard(
                    &Filter::Any,
                    PlayerRel::EachPlayer
                ))],
                targets = Some(TargetReq::up_to_x(TargetSpec::CardInGraveyard(
                    &Filter::Any,
                    PlayerRel::EachPlayer
                )))
            )
        ]
    },],
);
