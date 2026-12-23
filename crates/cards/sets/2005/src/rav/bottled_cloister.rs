//! Bottled Cloister — {4} — Artifact
//! Oracle: At the beginning of each opponent's upkeep, exile all cards from your hand face down.
//! Oracle: At the beginning of your upkeep, return all cards you own exiled with this artifact to your hand, then draw a card.
//! Set: RVR #252 — Ravnica Remastered | Scryfall ID: 432254fb-1024-4d22-8396-10e6fff8b4d8 | Oracle ID: 1fd5e5e7-f23d-4891-86c4-268195ea09fc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::BOTTLED_CLOISTER,
    oracle_id = "1fd5e5e7-f23d-4891-86c4-268195ea09fc",
    scryfall_id = "432254fb-1024-4d22-8396-10e6fff8b4d8",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bottled Cloister",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachOpponent
            },
            &[Effect::ExileFaceDown {
                cards: HiddenCards::Hand(PlayerRel::You),
                seen_by: HiddenSight::Nobody
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::MoveLinkedExile {
                    filter: &Filter::OwnedByYou,
                    to: ZoneRef::Hand
                },
                Effect::draw(1)
            ]
        ),
    ],
);
