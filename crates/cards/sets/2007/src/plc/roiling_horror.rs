//! Roiling Horror — {3}{B}{B} — Creature — Horror
//! Oracle: Roiling Horror's power and toughness are each equal to your life total minus the life total of an opponent with the most life.
//! Oracle: Suspend X—{X}{B}{B}{B}. X can't be 0. (Rather than cast this card from your hand, you may pay {X}{B}{B}{B} and exile it with X time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
//! Oracle: Whenever a time counter is removed from this card while it's exiled, target player loses 1 life and you gain 1 life.
//! Set: PLC #79 — Planar Chaos | Scryfall ID: f83006a5-c42b-4083-a246-f46b25412150 | Oracle ID: 52be9dd0-72f4-408b-ae3b-17a0362c2681
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ROILING_HORROR,
    oracle_id = "52be9dd0-72f4-408b-ae3b-17a0362c2681",
    scryfall_id = "f83006a5-c42b-4083-a246-f46b25412150",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Roiling Horror",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::Minus(
                    &PtCount::LifeTotal(PlayerRel::You),
                    &PtCount::GreatestLifeTotal(PlayerRel::EachOpponent)
                ),
                toughness_plus: 0
            }
        ),
        activated!(
            cost!("{X}{B}{B}{B}", ExileSelf),
            &[Effect::SuspendWithX],
            x_value = ActivationX::AtLeast(1),
            zone = ActivationZone::Hand
        ),
        triggered!(
            Trigger::TimeCounterRemoved(None),
            &[
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::Chosen
                },
                Effect::GainLife {
                    amount: Amount::Fixed(1)
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
            zone = TriggerZone::Exile
        ),
    ],
);
