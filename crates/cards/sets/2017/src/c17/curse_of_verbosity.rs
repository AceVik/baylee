//! Curse of Verbosity — {2}{U} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player is attacked, you draw a card. Each opponent attacking that player does the same.
//! Set: CLB #717 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: ff611add-0b1b-4008-a78b-e793ccb38260 | Oracle ID: c6f76fa7-095e-4bfe-a38c-5c4531880880
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Each opponent attacking that player."
static ATTACKERS: PlayerRel = PlayerRel::AttackersOf(Whose::EnchantedPlayer);

card!(
    index = index::CURSE_OF_VERBOSITY,
    oracle_id = "c6f76fa7-095e-4bfe-a38c-5c4531880880",
    scryfall_id = "ff611add-0b1b-4008-a78b-e793ccb38260",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Verbosity",
        mana_cost = mana!("{2}{U}"),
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
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::You
                },
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: ATTACKERS
                },
            ]
        ),
    ],
);
