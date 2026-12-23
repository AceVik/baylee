//! Chrome Dome as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::ARTIFACT, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::CHROME_DOME,
    oracle_id = "3dc71e16-b935-4ad7-b3f7-945ac2c179a7",
    scryfall_id = "994a01eb-2689-49e7-be23-0713da9da9a8",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Chrome Dome",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ROBOT, subtypes::creature::NINJA],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::ARTIFACT,
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 0)
        ),
        activated!(
            cost!("{5}"),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&TARGET1),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::SacrificeAtNextEndStep
            }],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
    ],
);
