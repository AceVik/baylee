//! Rogue Class — {U}{B} — Enchantment — Class
//! Oracle: (Gain the next level as a sorcery to add its ability.)
//! Oracle: Whenever a creature you control deals combat damage to a player, exile the top card of that player's library face down. You may look at it for as long as it remains exiled.
//! Oracle: {1}{U}{B}: Level 2
//! Oracle: Creatures you control have menace.
//! Oracle: {2}{U}{B}: Level 3
//! Oracle: You may play cards exiled with this Class, and you may spend mana as though it were mana of any color to cast those spells.
//! Set: AFR #230 — Adventures in the Forgotten Realms | Scryfall ID: 0727f65b-cfbe-47d5-87c6-239cf8d93ca6 | Oracle ID: 76f0f39a-ce1b-4935-a6b8-5c4e1a27ab24
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ROGUE_CLASS,
    oracle_id = "76f0f39a-ce1b-4935-a6b8-5c4e1a27ab24",
    scryfall_id = "0727f65b-cfbe-47d5-87c6-239cf8d93ca6",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rogue Class",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::CLASS],
    ),],
    abilities = &[
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::YOUR_CREATURE),
            &[Effect::ExileFaceDown {
                cards: HiddenCards::Top {
                    library: PlayerRel::EventPlayer,
                    count: Amount::Fixed(1)
                },
                seen_by: HiddenSight::You
            }]
        ),
        activated!(
            cost!("{1}{U}{B}"),
            &[Effect::SetClassLevel(2)],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::ClassLevelExactly(1))
        ),
        static_ability!(
            Filter::YOUR_CREATURE,
            Modifier::AddKeyword(KeywordSet::MENACE),
            condition = Some(Condition::ClassLevelAtLeast(2))
        ),
        activated!(
            cost!("{2}{U}{B}"),
            &[Effect::SetClassLevel(3)],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::ClassLevelExactly(2))
        ),
        static_ability!(
            Filter::Any,
            Modifier::ZonePlayGrant(ZonePlayGrant {
                who: PlayerRel::You,
                zones: AltCastZones::LinkedExile,
                grant_zone_permission: true,
                allow_lands: true,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal,
                mana_spending: ZonePlayManaSpending::AnyColor,
                rider: ZonePlayCastRider::None,
                your_turn_only: false,
                as_sorcery_only: false,
                mana_cost_must_contain: None
            }),
            condition = Some(Condition::ClassLevelAtLeast(3))
        ),
    ],
);
