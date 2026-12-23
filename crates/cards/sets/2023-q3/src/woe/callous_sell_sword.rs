//! Callous Sell-Sword // Burn Together — {1}{B} — Creature — Human Soldier // Sorcery — Adventure
//! Oracle: This creature enters with a +1/+1 counter on it for each creature that died under your control this turn.
//! Oracle: Target creature you control deals damage equal to its power to any other target. Then sacrifice it.
//! Set: WOE #221 — Wilds of Eldraine | Scryfall ID: 770ee3da-d33e-466f-9a2e-ad2d08ef5012 | Oracle ID: 0e7405e3-e9e6-4213-a73f-e0c01a7d6721
//! Face: Callous Sell-Sword — {1}{B} — Creature — Human Soldier
//! Face: Burn Together — {R} — Sorcery — Adventure
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CALLOUS_SELL_SWORD,
    oracle_id = "0e7405e3-e9e6-4213-a73f-e0c01a7d6721",
    scryfall_id = "770ee3da-d33e-466f-9a2e-ad2d08ef5012",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Callous Sell-Sword",
            mana_cost = mana!("{1}{B}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
            power = Some(2),
            toughness = Some(2),
            enter_modifiers = &[EnterModifier::WithCounters {
                kind: CounterKind::P1P1,
                amount: Amount::EnteredThisTurn {
                    filter: &Filter::YOUR_CREATURE,
                    from: Some(ZoneRef::Battlefield),
                    to: ZoneRef::Graveyard,
                    owner_or_ctrl: PlayerRel::EachPlayer,
                    exclude_source: false,
                },
            }],
        ),
        face!(
            name = "Burn Together",
            mana_cost = mana!("{R}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(
                &[Effect::RememberTargetsThen {
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[
                            Effect::WithSecondTarget(&[
                                Effect::EventObjectDealsDamageEqualToPower {
                                    target: TargetSpec::AnyTarget
                                }
                            ]),
                            Effect::SacrificeObject {
                                target: TargetSpec::EventObject
                            }
                        ]
                    }]
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
                second_targets = Some(
                    TargetReq::one(TargetSpec::AnyTarget)
                        .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
                )
            ),],
        ),
    ],
);
