//! Krovikan Horror as rules revision 5 holds it: played in part. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KROVIKAN_HORROR,
    oracle_id = "a4c15223-784f-43a7-8626-30f96ccfdcaf",
    scryfall_id = "8321977d-69bf-4e10-a776-8d714b0b9d46",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "at the beginning of the end step, if it is in your graveyard with exactly one card above it and that card is a creature card, you may return it to your hand, and {1}, sacrifice a creature deals 1 damage to any target; a creature card directly above it with other cards on top of that is not recognised, so the return happens less often than printed",
    ),
    faces = &[face!(
        name = "Krovikan Horror",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR, subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer,
            },
            &[Effect::MayDo {
                effects: &[Effect::ReturnToHand {
                    target: TargetSpec::ThisObject,
                }],
            }],
            zone = TriggerZone::Graveyard,
            condition = Some(Condition::All(&[
                Condition::GraveyardCardsAbove(&Filter::CREATURE, 1),
                Condition::Not(&Condition::GraveyardCardsAbove(&Filter::Any, 2)),
            ])),
        ),
        activated!(
            cost!("{1}", Sacrifice(&Filter::YOUR_CREATURE)),
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::AnyTarget,
            }],
            target = Some(TargetSpec::AnyTarget),
        ),
    ],
);
