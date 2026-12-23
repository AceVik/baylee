//! Hive Mind — {5}{U} — Enchantment
//! Oracle: Whenever a player casts an instant or sorcery spell, each other player copies that spell. Each of those players may choose new targets for their copy.
//! Set: M10 #54 — Magic 2010 | Scryfall ID: 88d50518-5cfc-45de-a125-acabf97b8743 | Oracle ID: f97e405d-4c24-4d4d-9e19-e349c073113c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HIVE_MIND,
    oracle_id = "f97e405d-4c24-4d4d-9e19-e349c073113c",
    scryfall_id = "88d50518-5cfc-45de-a125-acabf97b8743",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hive Mind",
        mana_cost = mana!("{5}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::INSTANT_OR_SORCERY),
        &[Effect::ForEachPlayer {
            players: PlayerRel::OtherThan(Whose::EventPlayer),
            effects: &[Effect::CopySpellOrAbility {
                target: TargetSpec::EventObject,
                controller: PlayerRel::EventPlayer,
                amount: Amount::Fixed(1),
                mods: &[],
                may_choose_new_targets: true,
            }],
        }]
    ),],
);
