//! Death by Dragons — {4}{R}{R} — Sorcery
//! Oracle: Each player other than target player creates a 5/5 red Dragon creature token with flying.
//! Set: CMA #80 — Commander Anthology | Scryfall ID: 7a43870a-ff5c-42a9-830d-3c8f2411c004 | Oracle ID: 88e912e3-0548-4a4a-94c1-c804093ca1b0
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::DEATH_BY_DRAGONS,
    oracle_id = "88e912e3-0548-4a4a-94c1-c804093ca1b0",
    scryfall_id = "7a43870a-ff5c-42a9-830d-3c8f2411c004",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Death by Dragons",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CreateTokensFor {
            player: PlayerRel::OtherThan(Whose::TargetPlayer),
            token: &generated_tokens::DRAGON_5_5_RED_FLYING,
            amount: Amount::Fixed(1),
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
