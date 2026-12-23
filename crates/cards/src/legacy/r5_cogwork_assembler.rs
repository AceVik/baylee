//! Cogwork Assembler as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::COGWORK_ASSEMBLER,
    oracle_id = "01cebebb-050c-4b69-8a13-c569183a3cc3",
    scryfall_id = "e4bfde3f-f7d3-4902-b3cd-23f3fa53eff4",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cogwork Assembler",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ASSEMBLY_WORKER],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{7}"),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::ARTIFACT),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::ExileAtNextEndStep
        }],
        target = Some(TargetSpec::Object(&Filter::ARTIFACT))
    ),],
);
