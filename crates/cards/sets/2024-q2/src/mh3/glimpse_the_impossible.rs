//! Glimpse the Impossible — {2}{R} — Sorcery
//! Oracle: Exile the top three cards of your library. You may play those cards this turn. At the beginning of the next end step, if any of those cards remain exiled, put them into your graveyard, then create a 0/1 colorless Eldrazi Spawn creature token for each card put into your graveyard this way. Those tokens have "Sacrifice this token: Add {C}."
//! Set: MH3 #124 — Modern Horizons 3 | Scryfall ID: 133ad0dd-5b61-4c38-9264-0b0e75b95d95 | Oracle ID: 7b70696e-b09e-4bc9-8438-d31075d78c0c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::GLIMPSE_THE_IMPOSSIBLE,
    oracle_id = "7b70696e-b09e-4bc9-8438-d31075d78c0c",
    scryfall_id = "133ad0dd-5b61-4c38-9264-0b0e75b95d95",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Glimpse the Impossible",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::ExileTop {
            who: PlayerRel::You,
            count: Amount::Fixed(3)
        },
        Effect::GrantExiledThisWayPermission(ExilePermission::play(PlayWindow::ThisTurn)),
        Effect::AtNextEndStepIfStillExiled {
            effects: &[Effect::CaptureAffected {
                first: &[Effect::ReturnDelayedExileToGraveyard],
                then: &[Effect::CreateTokenN {
                    token: &generated_tokens::ELDRAZI_SPAWN_0_1,
                    amount: Amount::CountOf {
                        filter: &Filter::IsRemembered,
                        zone: ZoneSel::GraveyardYou
                    }
                }]
            }]
        }
    ]),],
);
