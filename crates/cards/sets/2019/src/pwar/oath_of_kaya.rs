//! Oath of Kaya — {1}{W}{B} — Legendary Enchantment
//! Oracle: When Oath of Kaya enters, it deals 3 damage to any target and you gain 3 life.
//! Oracle: Whenever an opponent attacks a planeswalker you control with one or more creatures, Oath of Kaya deals 2 damage to that player and you gain 2 life.
//! Set: WAR #209 — War of the Spark | Scryfall ID: faba010d-5b1b-4562-91d6-ec55303c4dcd | Oracle ID: 8b3febb9-0597-46af-b005-982f1a31c83e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::OATH_OF_KAYA,
    oracle_id = "8b3febb9-0597-46af-b005-982f1a31c83e",
    scryfall_id = "faba010d-5b1b-4562-91d6-ec55303c4dcd",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Oath of Kaya",
        mana_cost = mana!("{1}{W}{B}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(3),
                    target: TargetSpec::AnyTarget
                },
                Effect::GainLife {
                    amount: Amount::Fixed(3)
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
        triggered!(
            Trigger::AttackersDeclaredAtTarget {
                attackers: &Filter::OPPONENT_CREATURE,
                attacked: AttackedTargetKind::YourPlaneswalker,
                exact_count: None
            },
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(2),
                    target: TargetSpec::Player(PlayerRel::EventPlayer)
                },
                Effect::GainLife {
                    amount: Amount::Fixed(2)
                },
            ]
        ),
    ],
);
