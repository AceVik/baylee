//! Battle Angels of Tyr — {2}{W}{W} — Creature — Angel Knight
//! Oracle: Flying, myriad
//! Oracle: Whenever this creature deals combat damage to a player, draw a card if that player has more cards in hand than each other player. Then you create a Treasure token if that player controls more lands than each other player. Then you gain 3 life if that player has more life than each other player.
//! Set: CLB #9 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 4c91dbf4-94fa-45d0-b8ed-a778b11d789b | Oracle ID: c2bd0c24-3973-48bc-a591-3779e3640c5d
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "That player has more … than each other player", of one measure each.
const fn leads(what: PlayerMeasure) -> Condition {
    Condition::PlayerIs(
        PlayerRel::DamagedPlayer,
        DefenderIs::Compared {
            what,
            op: AmountCmp::GreaterThan,
            with: ComparedWith::EachOtherPlayer,
        },
    )
}
const MORE_CARDS: Condition = leads(PlayerMeasure::CardsInHand);
const MORE_LANDS: Condition = leads(PlayerMeasure::Controls(&Filter::LAND));
const MORE_LIFE: Condition = leads(PlayerMeasure::Life);

card!(
    index = index::BATTLE_ANGELS_OF_TYR,
    oracle_id = "c2bd0c24-3973-48bc-a591-3779e3640c5d",
    scryfall_id = "4c91dbf4-94fa-45d0-b8ed-a778b11d789b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING.union(KeywordSet::MYRIAD),
    faces = &[face!(
        name = "Battle Angels of Tyr",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ANGEL, subtypes::creature::KNIGHT],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::MYRIAD)),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[
                Effect::IfCondition {
                    condition: MORE_CARDS,
                    then: &[Effect::draw(1)],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: MORE_LANDS,
                    then: &[Effect::CreateToken {
                        token: &tokens::TREASURE
                    }],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: MORE_LIFE,
                    then: &[Effect::gain_life(3)],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
