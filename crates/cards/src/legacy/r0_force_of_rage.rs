//! Force of Rage as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static COST1: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Red]));

card!(
    index = index::FORCE_OF_RAGE,
    oracle_id = "c019ed4d-33a3-48be-a38e-93e5d6161b1f",
    scryfall_id = "0aaa2d10-3725-4b3a-94fe-3c6648db9a2a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Force of Rage",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::INSTANT,
        alternative_costs = &[AlternativeCost {
            cost: cost!(ExileFromHand(&COST1)),
            condition: AltCondition::NotYourTurn
        }],
    ),],
    abilities = &[spell!(&[
        Effect::CreateTokenN {
            token: &generated_tokens::ELEMENTAL_3_1_RED_HASTE_TRAMPLE,
            amount: Amount::Fixed(2)
        },
        Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::Upkeep,
                whose: Some(PlayerRel::You),
                this_turn_only: false,
                recurring: false
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::EachCreatedToken,
            effects: &[Effect::SacrificeEvent]
        }
    ]),],
);
