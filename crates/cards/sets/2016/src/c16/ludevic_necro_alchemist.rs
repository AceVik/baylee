//! Ludevic, Necro-Alchemist — {1}{U}{R} — Legendary Creature — Human Wizard
//! Oracle: At the beginning of each player's end step, that player may draw a card if a player other than you lost life this turn.
//! Oracle: Partner (You can have two commanders if both have partner.)
//! Set: C16 #37 — Commander 2016 | Scryfall ID: f3e7a886-2593-4e6e-b9da-d7cb417cba08 | Oracle ID: 3b9d587c-39d2-44a2-9802-e4217ed389c0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LUDEVIC_NECRO_ALCHEMIST,
    oracle_id = "3b9d587c-39d2-44a2-9802-e4217ed389c0",
    scryfall_id = "f3e7a886-2593-4e6e-b9da-d7cb417cba08",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    partner = PartnerKind::Partner,
    faces = &[face!(
        name = "Ludevic, Necro-Alchemist",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer
        },
        // Asked as it resolves only: the sentence is no intervening "if".
        &[Effect::IfCondition {
            condition: Condition::AmountAtLeast(
                Amount::LifeLostThisTurn(PlayerRel::EachOtherPlayer),
                1
            ),
            then: &[Effect::MayDoFor {
                player: PlayerRel::ActivePlayer,
                effects: &[Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::ActivePlayer
                }]
            }],
            otherwise: &[]
        }]
    ),],
);
