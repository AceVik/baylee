//! Curse of Bounty — {1}{G} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player is attacked, untap all nonland permanents you control. Each opponent attacking that player untaps all nonland permanents they control.
//! Set: C17 #30 — Commander 2017 | Scryfall ID: 2f497641-b73a-4399-bc89-5274c42e17cc | Oracle ID: b6689782-08d8-48e1-a05d-cd040dfe85bc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOURS: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);
static THEIRS: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::ControlledBy(PlayerRel::EventPlayer),
]);

card!(
    index = index::CURSE_OF_BOUNTY,
    oracle_id = "b6689782-08d8-48e1-a05d-cd040dfe85bc",
    scryfall_id = "2f497641-b73a-4399-bc89-5274c42e17cc",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Bounty",
        mana_cost = mana!("{1}{G}"),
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
                Effect::UntapAll { filter: &YOURS },
                Effect::ForEachPlayer {
                    players: PlayerRel::AttackersOf(Whose::EnchantedPlayer),
                    effects: &[Effect::UntapAll { filter: &THEIRS }],
                },
            ]
        ),
    ],
);
