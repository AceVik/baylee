//! Not Forgotten — {1}{W} — Sorcery
//! Oracle: Put target card from a graveyard on your choice of the top or bottom of its owner's library. Create a 1/1 white Spirit creature token with flying.
//! Set: SOI #30 — Shadows over Innistrad | Scryfall ID: 66ecdadf-56f7-4dfb-9c3c-7d240ba19b00 | Oracle ID: e0fa6d08-1808-4a29-b1e4-5cec9d31d798
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static A_CARD: TargetSpec = TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::EachPlayer);

card!(
    index = index::NOT_FORGOTTEN,
    oracle_id = "e0fa6d08-1808-4a29-b1e4-5cec9d31d798",
    scryfall_id = "66ecdadf-56f7-4dfb-9c3c-7d240ba19b00",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Not Forgotten",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::ChooseOne {
                choices: &[
                    Effect::GraveyardToTop { target: A_CARD },
                    Effect::PutOnBottomOfLibraryFromGraveyard { target: A_CARD }
                ]
            },
            Effect::CreateToken {
                token: &generated_tokens::SPIRIT_1_1_WHITE_FLYING
            }
        ],
        targets = Some(TargetReq::one(A_CARD))
    ),],
);
