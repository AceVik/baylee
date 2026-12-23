//! Curse of Echoes — {4}{U} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player casts an instant or sorcery spell, each other player may copy that spell and may choose new targets for the copy they control.
//! Set: DKA #34 — Dark Ascension | Scryfall ID: 147dbe42-665a-4e21-b405-d17554d5efcf | Oracle ID: c99bac4b-7eec-4fdf-b344-0cf9639ff073
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CURSED_SPELL: Filter = Filter::And(&[
    Filter::INSTANT_OR_SORCERY,
    Filter::ControlledBy(PlayerRel::EnchantedPlayer),
]);

card!(
    index = index::CURSE_OF_ECHOES,
    oracle_id = "c99bac4b-7eec-4fdf-b344-0cf9639ff073",
    scryfall_id = "147dbe42-665a-4e21-b405-d17554d5efcf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Echoes",
        mana_cost = mana!("{4}{U}"),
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
            Trigger::SpellCast(&CURSED_SPELL),
            &[Effect::CaptureAffected {
                first: &[Effect::AskPlayers {
                    players: PlayerRel::OtherThan(Whose::EventPlayer),
                    hand: 0,
                }],
                then: &[Effect::ForEachPlayer {
                    players: PlayerRel::RememberedPlayer,
                    effects: &[Effect::CopySpellOrAbility {
                        target: TargetSpec::EventObject,
                        controller: PlayerRel::EventPlayer,
                        amount: Amount::Fixed(1),
                        mods: &[],
                        may_choose_new_targets: true,
                    }],
                }],
            }]
        ),
    ],
);
