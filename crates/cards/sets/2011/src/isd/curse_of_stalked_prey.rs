//! Curse of Stalked Prey — {1}{R} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever a creature deals combat damage to enchanted player, put a +1/+1 counter on that creature.
//! Set: ISD #136 — Innistrad | Scryfall ID: 11a18883-8990-40a0-bcb2-e01d0e82bfad | Oracle ID: 7971a2a6-f89f-46a5-9008-96cfa49de41a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CURSE_OF_STALKED_PREY,
    oracle_id = "7971a2a6-f89f-46a5-9008-96cfa49de41a",
    scryfall_id = "11a18883-8990-40a0-bcb2-e01d0e82bfad",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Stalked Prey",
        mana_cost = mana!("{1}{R}"),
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
            Trigger::DamageAtOnce {
                source: &Filter::CREATURE,
                to: DealtTo::Player(PlayerRel::EnchantedPlayer),
                combat: Some(true),
                once: OncePer::Source
            },
            &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
