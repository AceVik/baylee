//! Curse of Opulence — {R} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player is attacked, create a Gold token. Each opponent attacking that player does the same. (A Gold token is an artifact with "Sacrifice this token: Add one mana of any color.")
//! Set: TDC #209 — Tarkir: Dragonstorm Commander | Scryfall ID: 494a6f50-9cd3-4bfc-9382-dce4f7047a81 | Oracle ID: ba0d3df2-3acf-46d7-8d64-8d67d1579adc
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Each opponent attacking that player."
static ATTACKERS: PlayerRel = PlayerRel::AttackersOf(Whose::EnchantedPlayer);

card!(
    index = index::CURSE_OF_OPULENCE,
    oracle_id = "ba0d3df2-3acf-46d7-8d64-8d67d1579adc",
    scryfall_id = "494a6f50-9cd3-4bfc-9382-dce4f7047a81",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Opulence",
        mana_cost = mana!("{R}"),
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
                    token: &generated_tokens::GOLD,
                    amount: Amount::Fixed(1)
                },
                Effect::CreateTokensFor {
                    player: ATTACKERS,
                    token: &generated_tokens::GOLD,
                    amount: Amount::Fixed(1)
                },
            ]
        ),
    ],
);
