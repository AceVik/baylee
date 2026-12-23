//! Vish Kal, Blood Arbiter — {4}{W}{B}{B} — Legendary Creature — Vampire
//! Oracle: Flying, lifelink
//! Oracle: Sacrifice a creature: Put X +1/+1 counters on Vish Kal, where X is the sacrificed creature's power.
//! Oracle: Remove all +1/+1 counters from Vish Kal: Target creature gets -1/-1 until end of turn for each +1/+1 counter removed this way.
//! Set: 2XM #226 — Double Masters | Scryfall ID: ba5f9d21-4cc9-4b7e-9f55-322dcf91c1b7 | Oracle ID: ba3bfe0c-2bd6-469c-802c-440b7caf7fb5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VISH_KAL_BLOOD_ARBITER,
    oracle_id = "ba3bfe0c-2bd6-469c-802c-440b7caf7fb5",
    scryfall_id = "ba5f9d21-4cc9-4b7e-9f55-322dcf91c1b7",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING.union(KeywordSet::LIFELINK),
    faces = &[face!(
        name = "Vish Kal, Blood Arbiter",
        mana_cost = mana!("{4}{W}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!(Sacrifice(&Filter::CREATURE)),
            &[Effect::AddCounterSource {
                kind: CounterKind::P1P1,
                amount: Amount::SacrificedPower
            }]
        ),
        // "Remove all" leaves no number to choose: X is what is there.
        activated!(
            cost!(RemoveCounterSelfX {
                kind: CounterKind::P1P1
            }),
            &[Effect::PumpTarget {
                power: Amount::NegX,
                toughness: Amount::NegX,
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE)),
            x_value = ActivationX::Defined(Amount::CountersOnSource(CounterKind::P1P1))
        ),
    ],
);
