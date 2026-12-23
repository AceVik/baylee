//! Spinal Embrace — {3}{U}{U}{B} — Instant
//! Oracle: Cast this spell only during combat.
//! Oracle: Untap target creature you don't control and gain control of it. It gains haste until end of turn. At the beginning of the next end step, sacrifice it. If you do, you gain life equal to its toughness.
//! Set: DMR #201 — Dominaria Remastered | Scryfall ID: cd12b2d6-3940-4d47-8c76-ae73b8a14b15 | Oracle ID: 4cf3fb65-9107-428a-8853-029ec97112b5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOUR_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::SPINAL_EMBRACE,
    oracle_id = "4cf3fb65-9107-428a-8853-029ec97112b5",
    scryfall_id = "cd12b2d6-3940-4d47-8c76-ae73b8a14b15",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spinal Embrace",
        mana_cost = mana!("{3}{U}{U}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::GainControlEx {
                target: TargetSpec::Object(&NOT_YOUR_CREATURE),
                to: PlayerRel::You,
                duration: Duration::Indefinitely,
                untap: true,
                haste_until_eot: true
            },
            Effect::AtNextEndStep {
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::SacrificeObject {
                        target: TargetSpec::EventObject
                    }],
                    then: &[Effect::GainLife {
                        amount: Amount::RememberedToughness
                    }]
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOUR_CREATURE))),
        condition = Some(Condition::DuringCombat)
    ),],
);
