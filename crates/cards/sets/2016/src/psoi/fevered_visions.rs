//! Fevered Visions — {1}{U}{R} — Enchantment
//! Oracle: At the beginning of each player's end step, that player draws a card. If the player is your opponent and has four or more cards in hand, this enchantment deals 2 damage to that player.
//! Set: SOI #244 — Shadows over Innistrad | Scryfall ID: 3ee3fc2b-c2e4-421d-ac1d-6a111bb44f44 | Oracle ID: 70763549-4b4e-4cb8-8c02-0639ba18bb1a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FEVERED_VISIONS,
    oracle_id = "70763549-4b4e-4cb8-8c02-0639ba18bb1a",
    scryfall_id = "3ee3fc2b-c2e4-421d-ac1d-6a111bb44f44",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fevered Visions",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer
        },
        &[
            Effect::DrawCardsFor {
                who: PlayerRel::ActivePlayer,
                amount: Amount::Fixed(1)
            },
            // Counted after the draw.
            Effect::IfCondition {
                condition: Condition::All(&[
                    Condition::OpponentsTurn,
                    Condition::AmountAtLeast(Amount::HandSize(PlayerRel::ActivePlayer), 4)
                ]),
                then: &[Effect::DealDamage {
                    amount: Amount::Fixed(2),
                    target: TargetSpec::Player(PlayerRel::ActivePlayer)
                }],
                otherwise: &[]
            }
        ]
    ),],
);
