//! Staff of the Storyteller — {1}{W} — Artifact
//! Oracle: When this artifact enters, create a 1/1 white Spirit creature token with flying.
//! Oracle: Whenever you create one or more creature tokens, put a story counter on this artifact.
//! Oracle: {W}, {T}, Remove a story counter from this artifact: Draw a card.
//! Set: FRC #34 — Reality Fracture Commander | Scryfall ID: f9321060-c1bf-4190-aaf6-253d6df64237 | Oracle ID: 0c4e2c90-c17b-42cc-b4d7-cf75970fbe90
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::STAFF_OF_THE_STORYTELLER,
    oracle_id = "0c4e2c90-c17b-42cc-b4d7-cf75970fbe90",
    scryfall_id = "f9321060-c1bf-4190-aaf6-253d6df64237",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Staff of the Storyteller",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::SPIRIT_1_1_WHITE_FLYING
            }]
        ),
        triggered!(
            Trigger::AtOnce {
                what: AtOnce::TokensCreated(PlayerRel::You),
                filter: &Filter::CREATURE
            },
            &[Effect::AddCounterSource {
                kind: counters::STORY,
                amount: Amount::Fixed(1)
            }]
        ),
        activated!(
            cost!("{W}", TapSelf, RemoveCounterSelf(counters::STORY, 1)),
            &[Effect::DrawCards {
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
