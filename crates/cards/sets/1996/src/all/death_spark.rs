//! Death Spark — {R} — Instant
//! Oracle: Death Spark deals 1 damage to any target.
//! Oracle: At the beginning of your upkeep, if this card is in your graveyard with a creature card directly above it, you may pay {1}. If you do, return this card to your hand.
//! Set: ME2 #123 — Masters Edition II | Scryfall ID: 778d3497-2067-4d61-a322-5efb776dbaf1 | Oracle ID: 4b23a89c-89ba-41ad-b894-ec02221689eb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DEATH_SPARK,
    oracle_id = "4b23a89c-89ba-41ad-b894-ec02221689eb",
    scryfall_id = "778d3497-2067-4d61-a322-5efb776dbaf1",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Death Spark",
        mana_cost = mana!("{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[
        spell!(
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::AnyTarget
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{1}"),
                effects: &[Effect::ReturnToHand {
                    target: TargetSpec::ThisObject
                }]
            }],
            zone = TriggerZone::Graveyard,
            condition = Some(Condition::GraveyardCardDirectlyAbove(&Filter::CREATURE))
        ),
    ],
);
