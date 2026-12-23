//! Vedalken Anatomist — {2}{U} — Creature — Phyrexian Vedalken Wizard
//! Oracle: {2}{U}, {T}: Put a -1/-1 counter on target creature. You may tap or untap that creature.
//! Set: MBS #36 — Mirrodin Besieged | Scryfall ID: 0c13bb9b-c4e9-4b82-852a-dbd5602b1aa9 | Oracle ID: 7719fd5d-c9dc-49b8-87b4-24f7d42af62f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VEDALKEN_ANATOMIST,
    oracle_id = "7719fd5d-c9dc-49b8-87b4-24f7d42af62f",
    scryfall_id = "0c13bb9b-c4e9-4b82-852a-dbd5602b1aa9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vedalken Anatomist",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::PHYREXIAN,
            subtypes::creature::VEDALKEN,
            subtypes::creature::WIZARD
        ],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{2}{U}", TapSelf),
        &[
            Effect::AddCounter {
                kind: CounterKind::M1M1,
                amount: Amount::Fixed(1)
            },
            Effect::MayDo {
                effects: &[Effect::ToggleTapTarget]
            }
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
