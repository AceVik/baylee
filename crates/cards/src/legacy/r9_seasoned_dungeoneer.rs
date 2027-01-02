//! Seasoned Dungeoneer as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::Attacking,
        Filter::HasSubtype(subtypes::creature::CLERIC),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::Attacking,
        Filter::HasSubtype(subtypes::creature::ROGUE),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::Attacking,
        Filter::HasSubtype(subtypes::creature::WARRIOR),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::Attacking,
        Filter::HasSubtype(subtypes::creature::WIZARD),
    ]),
]);

card!(
    index = index::SEASONED_DUNGEONEER,
    oracle_id = "5ea675aa-88d6-4387-a14d-e606fa9c3aec",
    scryfall_id = "7fee3f76-20a8-4621-84fb-ddf79c955532",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Seasoned Dungeoneer",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::TakeInitiative(PlayerRel::You)]),
        triggered!(
            Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
            &[
                Effect::ModifyTargets {
                    modifier: Modifier::ProtectionFrom(&Filter::CREATURE),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::Explore {
                    target: TargetSpec::Object(&TARGET1)
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
    ],
);
