//! Urza's Saga as rules revision 0 plays it: chapter III searches by mana
//! value at most 1 (report 01a23e82; fixed in revision 1). A verbatim copy
//! of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::{enchantment, land};

use crate::tokens::CONSTRUCT_ARTIFACT_0_0 as CONSTRUCT;

card!(
    index = index::URZA_S_SAGA,
    oracle_id = "4c6a0c30-b547-4eff-8ff4-0ca25803c076",
    scryfall_id = "c1e0f201-42cb-46a1-901a-65bb4fc18f6c",
    faces = &[face!(
        name = "Urza's Saga",
        types = TypeSet::LAND.union(TypeSet::ENCHANTMENT),
        subtypes = &[land::URZA_S, enchantment::SAGA],
    )],
    coverage = Coverage::Implemented,
    abilities = &[
        chapter!(
            1,
            &[Effect::continuous(
                &Filter::This,
                Modifier::GrantActivated {
                    cost: Cost::TAP,
                    effects: &[Effect::mana(ManaColor::Colorless, 1)],
                    mana_ability: true,
                },
                Duration::WhileSourceOnBattlefield,
            )]
        ),
        chapter!(
            2,
            &[Effect::continuous(
                &Filter::This,
                Modifier::GrantActivated {
                    cost: cost!("{2}", TapSelf),
                    effects: &[Effect::CreateTokenPtPerCount {
                        token: &CONSTRUCT,
                        filter: &Filter::ARTIFACT,
                        p: 1,
                        t: 1,
                    }],
                    mana_ability: false,
                },
                Duration::WhileSourceOnBattlefield,
            )]
        ),
        chapter!(
            3,
            &[Effect::SearchLibrary {
                filter: &Filter::And(&[Filter::ARTIFACT, Filter::CmcAtMost(1)]),
                finds: &[Find::BATTLEFIELD],
                optional: false,
            }]
        ),
    ],
);
