//! Kitsune Palliator — {2}{W} — Creature — Fox Cleric
//! Oracle: {T}: Prevent the next 1 damage that would be dealt to each creature and each player this turn.
//! Set: BOK #14 — Betrayers of Kamigawa | Scryfall ID: eb981f8b-4f03-4fd2-a255-b10635958bfd | Oracle ID: ed854708-5a65-4293-bebc-d7c639407ba5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KITSUNE_PALLIATOR,
    oracle_id = "ed854708-5a65-4293-bebc-d7c639407ba5",
    scryfall_id = "eb981f8b-4f03-4fd2-a255-b10635958bfd",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kitsune Palliator",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FOX, subtypes::creature::CLERIC],
        power = Some(0),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[
            Effect::ForEachMatching {
                filter: &Filter::CREATURE,
                effects: &[Effect::PreventNextDamage {
                    target: TargetSpec::EventObject,
                    amount: Amount::Fixed(1)
                }]
            },
            Effect::PreventNextDamage {
                target: TargetSpec::Player(PlayerRel::EachPlayer),
                amount: Amount::Fixed(1)
            }
        ]
    ),],
);
