//! Helm of the Host as rules revision 5 holds it: its token has haste as part
//! of the copy, so a copy of the token has it too. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::artifact;

card!(
    index = index::HELM_OF_THE_HOST,
    oracle_id = "83b43aba-bf9c-4da2-967d-9daa632e97d2",
    scryfall_id = "70ffc71f-328d-421d-926b-6f2e45ffb812",
    faces = &[face!(
        name = "Helm of the Host",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[artifact::EQUIPMENT],
    )],
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You,
            },
            &[Effect::CreateTokenCopyOfEquipped {
                kicked_bonus: 0,
                mods: &[
                    CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY),
                    CopyMod::AddKeyword(KeywordSet::HASTE),
                ],
            }]
        ),
        equip!("{5}"),
    ],
);
