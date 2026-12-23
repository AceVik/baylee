//! Krovikan Vampire as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KROVIKAN_VAMPIRE,
    oracle_id = "8fa93c01-f9ea-4d48-a040-418d1ca6be19",
    scryfall_id = "fa1e779a-7075-49f0-b62e-936ad554d036",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Krovikan Vampire",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer
        },
        &[Effect::ForEachCreatureDamagedBySourceThatDiedThisTurn {
            effects: &[
                Effect::GraveyardToBattlefield {
                    target: TargetSpec::EventObject,
                    owner_control: false,
                    counters: None,
                },
                Effect::CreateDelayedObserver {
                    watch: TargetSpec::ThisObject,
                    when: DelayedObservation::YouLoseControl,
                    about: TargetSpec::EventObject,
                    effects: &[Effect::SacrificeEvent],
                },
            ],
        }],
        condition = Some(Condition::CreatureDamagedBySourceDiedThisTurn),
    )],
);
