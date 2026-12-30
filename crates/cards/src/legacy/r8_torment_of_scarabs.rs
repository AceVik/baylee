//! Torment of Scarabs as rules revision 8 holds it: Failure to pay the upkeep
//! cost causes no life loss. Fixed in revision 9 (`COMPAT(rules_revision 9)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);

card!(
    index = index::TORMENT_OF_SCARABS,
    oracle_id = "4ba5bcee-fc95-4d05-965e-b1762529ec5f",
    scryfall_id = "9120abf5-9ad4-41bb-ba63-a593fcd208d0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Torment of Scarabs",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyPlayer
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EnchantedPlayer
            },
            &[Effect::PlayerMayPayOneOfCostsOr {
                player: PlayerRel::EventPlayer,
                costs: &[CostPart::Sacrifice(&COST1), CostPart::Discard(&Filter::Any)],
                otherwise: &[Effect::LoseLife {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::ControllerOfTarget
                }]
            }]
        ),
    ],
);
