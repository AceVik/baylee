//! Orcish Mine — {1}{R}{R} — Enchantment — Aura
//! Oracle: Enchant land
//! Oracle: This Aura enters with three ore counters on it.
//! Oracle: At the beginning of your upkeep and whenever enchanted land becomes tapped, remove an ore counter from this Aura.
//! Oracle: When the last ore counter is removed from this Aura, destroy enchanted land and this Aura deals 2 damage to that land's controller.
//! Set: HML #78 — Homelands | Scryfall ID: 3a630875-b43d-4591-992c-117e1212fa34 | Oracle ID: a6bfa03e-6317-4550-960b-fbd2a30e521f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ORCISH_MINE,
    oracle_id = "a6bfa03e-6317-4550-960b-fbd2a30e521f",
    scryfall_id = "3a630875-b43d-4591-992c-117e1212fa34",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Orcish Mine",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: counters::ORE,
            amount: Amount::Fixed(3)
        }],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::LAND)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::RemoveCounterSelf {
                kind: counters::ORE,
                n: 1
            }]
        ),
        triggered!(
            Trigger::BecomesTapped(&Filter::AttachedToBySource),
            &[Effect::RemoveCounterSelf {
                kind: counters::ORE,
                n: 1
            }]
        ),
        triggered!(
            Trigger::LastCounterRemoved {
                kind: counters::ORE,
                by: None
            },
            &[Effect::CaptureMatching {
                filter: &Filter::AttachedToBySource,
                then: &[
                    Effect::DestroyAll {
                        filter: &Filter::IsRemembered,
                        no_regen: false
                    },
                    Effect::DealDamage {
                        amount: Amount::Fixed(2),
                        target: TargetSpec::Player(PlayerRel::RememberedController)
                    }
                ]
            }]
        ),
    ],
);
