//! Fungal Behemoth — {3}{G} — Creature — Fungus
//! Oracle: Fungal Behemoth's power and toughness are each equal to the number of +1/+1 counters on creatures you control.
//! Oracle: Suspend X—{X}{G}{G}. X can't be 0. (Rather than cast this card from your hand, you may pay {X}{G}{G} and exile it with X time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
//! Oracle: Whenever a time counter is removed from this card while it's exiled, you may put a +1/+1 counter on target creature.
//! Set: PLC #128 — Planar Chaos | Scryfall ID: 53c1910b-9475-4551-b9a0-4b24511a6f98 | Oracle ID: 844f1fb4-81d2-4a2a-9de7-20e6bf37d77b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FUNGAL_BEHEMOTH,
    oracle_id = "844f1fb4-81d2-4a2a-9de7-20e6bf37d77b",
    scryfall_id = "53c1910b-9475-4551-b9a0-4b24511a6f98",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fungal Behemoth",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FUNGUS],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::TotalCountersAmong {
                    filter: &Filter::YOUR_CREATURE,
                    kind: Some(CounterKind::P1P1)
                },
                toughness_plus: 0
            }
        ),
        activated!(
            cost!("{X}{G}{G}", ExileSelf),
            &[Effect::SuspendWithX],
            x_value = ActivationX::AtLeast(1),
            zone = ActivationZone::Hand
        ),
        triggered!(
            Trigger::TimeCounterRemoved(None),
            &[Effect::MayDo {
                effects: &[Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
            zone = TriggerZone::Exile
        ),
    ],
);
