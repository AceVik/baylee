//! Watcher of Hours — {5}{U} — Creature — Sphinx
//! Oracle: Flying, ward {3}
//! Oracle: Whenever you remove a time counter from this card while it's exiled, surveil 1.
//! Oracle: Suspend 6—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with six time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
//! Set: MKC #25 — Murders at Karlov Manor Commander | Scryfall ID: d827fc3c-bc86-4ee9-9db9-461cb0276f6b | Oracle ID: b2354092-7a4c-4e69-9c0a-0a2e146dc00c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WATCHER_OF_HOURS,
    oracle_id = "b2354092-7a4c-4e69-9c0a-0a2e146dc00c",
    scryfall_id = "d827fc3c-bc86-4ee9-9db9-461cb0276f6b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Watcher of Hours",
        mana_cost = mana!("{5}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPHINX],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 3 },
        triggered!(
            Trigger::TimeCounterRemoved(Some(PlayerRel::You)),
            &[Effect::surveil(1)],
            zone = TriggerZone::Exile
        ),
        AbilityDef::Suspend {
            counters: 6,
            cost: mana!("{1}{U}")
        },
    ],
);
