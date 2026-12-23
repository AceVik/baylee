//! Arwen, Mortal Queen — {1}{G}{W} — Legendary Creature — Elf Noble
//! Oracle: Arwen enters with an indestructible counter on her.
//! Oracle: {1}, Remove an indestructible counter from Arwen: Another target creature gains indestructible until end of turn. Put a +1/+1 counter and a lifelink counter on that creature and a +1/+1 counter and a lifelink counter on Arwen.
//! Set: LTR #193 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 547f92d4-cd1d-4ca7-a6e2-6473b4d3c832 | Oracle ID: 9519a4ea-c4a0-4127-b06a-aac9ffaf7a32
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ARWEN_MORTAL_QUEEN,
    oracle_id = "9519a4ea-c4a0-4127-b06a-aac9ffaf7a32",
    scryfall_id = "547f92d4-cd1d-4ca7-a6e2-6473b4d3c832",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Arwen, Mortal Queen",
        mana_cost = mana!("{1}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::NOBLE],
        power = Some(2),
        toughness = Some(2),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::Indestructible,
            amount: Amount::Fixed(1)
        }],
    ),],
    abilities = &[activated!(
        cost!(
            "{1}",
            RemoveCounterSelf {
                kind: CounterKind::Indestructible,
                n: 1
            }
        ),
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::INDESTRUCTIBLE,
                duration: Duration::UntilEndOfTurn
            },
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::AddCounter {
                kind: CounterKind::Lifelink,
                amount: Amount::Fixed(1)
            },
            Effect::AddCounterFilter {
                filter: &Filter::This,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::AddCounterFilter {
                filter: &Filter::This,
                kind: CounterKind::Lifelink,
                amount: Amount::Fixed(1)
            }
        ],
        target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE))
    ),],
);
