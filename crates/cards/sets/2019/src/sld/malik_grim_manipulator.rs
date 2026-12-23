//! Malik, Grim Manipulator — {2}{R}{W}{B} — Legendary Creature — Human Rogue
//! Oracle: When Malik, Grim Manipulator enters, you and target opponent each secretly choose a creature that player controls. Then those choices are revealed, and that player sacrifices those creatures.
//! Oracle: Whenever an opponent sacrifices a creature, you create a Treasure token.
//! Set: SLX #23 — Universes Within | Scryfall ID: 5cf4fee3-3059-4ca4-a47d-0848410b294d | Oracle ID: 416608a1-89a4-44ce-8fd0-fab6b023d3d4
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MALIK_GRIM_MANIPULATOR,
    oracle_id = "416608a1-89a4-44ce-8fd0-fab6b023d3d4",
    scryfall_id = "5cf4fee3-3059-4ca4-a47d-0848410b294d",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Malik, Grim Manipulator",
        mana_cost = mana!("{2}{R}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SecretlyChooseSacrifice {
                choosers: PlayerRel::YouAndTargetOpponent,
                from: PlayerRel::Chosen,
                filter: &Filter::CREATURE,
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::EachOpponent,
                filter: &Filter::CREATURE
            },
            &[Effect::CreateToken {
                token: &generated_tokens::TREASURE
            }]
        ),
    ],
);
