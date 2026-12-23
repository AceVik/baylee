//! Curse of Vitality — {2}{W} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player is attacked, you gain 2 life. Each opponent attacking that player does the same.
//! Set: C17 #3 — Commander 2017 | Scryfall ID: c1a80504-d991-4eef-8407-2acf444401f0 | Oracle ID: 6d2eb412-e09b-4ab3-8653-b458e9f38eff
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Each opponent attacking that player."
static ATTACKERS: PlayerRel = PlayerRel::AttackersOf(Whose::EnchantedPlayer);

card!(
    index = index::CURSE_OF_VITALITY,
    oracle_id = "6d2eb412-e09b-4ab3-8653-b458e9f38eff",
    scryfall_id = "c1a80504-d991-4eef-8407-2acf444401f0",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Vitality",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyPlayer
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::PlayerAttacked(PlayerRel::EnchantedPlayer),
            &[
                Effect::GainLife {
                    amount: Amount::Fixed(2)
                },
                Effect::GainLifeFor {
                    amount: Amount::Fixed(2),
                    who: ATTACKERS
                },
            ]
        ),
    ],
);
