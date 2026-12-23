//! Soulbright Flamekin — {1}{R} — Creature — Elemental Shaman
//! Oracle: {2}: Target creature gains trample until end of turn. If this is the third time this ability has resolved this turn, you may add {R}{R}{R}{R}{R}{R}{R}{R}.
//! Set: A25 #151 — Masters 25 | Scryfall ID: 945c52c8-a2c3-4f48-a5c3-2db92011e0cc | Oracle ID: 7ea8426a-3b66-4fd0-9863-2b68d379671f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOULBRIGHT_FLAMEKIN,
    oracle_id = "7ea8426a-3b66-4fd0-9863-2b68d379671f",
    scryfall_id = "945c52c8-a2c3-4f48-a5c3-2db92011e0cc",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Soulbright Flamekin",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SHAMAN],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{2}"),
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::TRAMPLE,
                duration: Duration::UntilEndOfTurn
            },
            Effect::IfResolvedTimesThisTurn {
                times: 3,
                then: &[Effect::MayDo {
                    effects: &[Effect::mana(ManaColor::Red, 8)]
                }]
            }
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
