//! Knollspine Dragon — {5}{R}{R} — Creature — Dragon
//! Oracle: Flying
//! Oracle: When this creature enters, you may discard your hand and draw cards equal to the damage dealt to target opponent this turn.
//! Set: SHM #98 — Shadowmoor | Scryfall ID: bfcfec58-bfe4-4b04-80e3-ee11c44e91a7 | Oracle ID: 9d834f1b-a4b5-4676-bb6d-2ffc6b3bccd2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KNOLLSPINE_DRAGON,
    oracle_id = "9d834f1b-a4b5-4676-bb6d-2ffc6b3bccd2",
    scryfall_id = "bfcfec58-bfe4-4b04-80e3-ee11c44e91a7",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Knollspine Dragon",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(7),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[
                Effect::DiscardHand {
                    who: PlayerRel::You
                },
                Effect::DrawCards {
                    amount: Amount::DamageThisTurn {
                        to: DamageTo::Player(PlayerRel::TargetPlayerOrController),
                        by: &Filter::Any,
                        combat: None
                    }
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
