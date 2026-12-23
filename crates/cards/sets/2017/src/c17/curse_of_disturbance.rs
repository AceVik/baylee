//! Curse of Disturbance — {2}{B} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player is attacked, create a 2/2 black Zombie creature token. Each opponent attacking that player does the same.
//! Set: C21 #138 — Commander 2021 | Scryfall ID: 80d42b98-62d2-4ca6-8478-36222d709048 | Oracle ID: 6cbd36d9-de47-41b0-9ef4-a72ca01adccd
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Each opponent attacking that player."
static ATTACKERS: PlayerRel = PlayerRel::AttackersOf(Whose::EnchantedPlayer);

card!(
    index = index::CURSE_OF_DISTURBANCE,
    oracle_id = "6cbd36d9-de47-41b0-9ef4-a72ca01adccd",
    scryfall_id = "80d42b98-62d2-4ca6-8478-36222d709048",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Disturbance",
        mana_cost = mana!("{2}{B}"),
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
                Effect::CreateTokensFor {
                    player: PlayerRel::You,
                    token: &generated_tokens::ZOMBIE_2_2_BLACK,
                    amount: Amount::Fixed(1)
                },
                Effect::CreateTokensFor {
                    player: ATTACKERS,
                    token: &generated_tokens::ZOMBIE_2_2_BLACK,
                    amount: Amount::Fixed(1)
                },
            ]
        ),
    ],
);
