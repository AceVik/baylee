//! Rally the Ancestors — {X}{W}{W} — Instant
//! Oracle: Return each creature card with mana value X or less from your graveyard to the battlefield. Exile those creatures at the beginning of your next upkeep. Exile Rally the Ancestors.
//! Set: FRF #22 — Fate Reforged | Scryfall ID: 6d9efacb-9d7c-41f4-9b11-59df1be50e11 | Oracle ID: 9d612686-2d7f-49a3-b9c4-1e99a30134f6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CHEAP_CREATURES: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMostX]);

card!(
    index = index::RALLY_THE_ANCESTORS,
    oracle_id = "9d612686-2d7f-49a3-b9c4-1e99a30134f6",
    scryfall_id = "6d9efacb-9d7c-41f4-9b11-59df1be50e11",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rally the Ancestors",
        mana_cost = mana!("{X}{W}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::CaptureAffected {
            first: &[Effect::YourGraveyardToBattlefield {
                filter: &CHEAP_CREATURES,
                tapped: false
            }],
            then: &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::Upkeep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::AllMatching(&Filter::IsRemembered),
                effects: &[Effect::ExileAll {
                    filter: &Filter::IsRemembered,
                    linked: false
                }]
            }]
        },
        Effect::ExileSource,
    ])],
);
