//! Urza's Saga — (no cost) — Enchantment Land — Urza's Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — This Saga gains "{T}: Add {C}."
//! Oracle: II — This Saga gains "{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'"
//! Oracle: III — Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle.
//! Set: MH2 #259 — Modern Horizons 2 | Scryfall ID: c1e0f201-42cb-46a1-901a-65bb4fc18f6c | Oracle ID: 4c6a0c30-b547-4eff-8ff4-0ca25803c076
// IMPLEMENTED — full saga: chapter I grants {T}: Add {C} (and nothing else
// does — the Saga makes no mana until chapter I resolves), chapter II grants
// the Construct ability
// (GrantActivated + per-artifact P/T token), chapter III tutors an
// artifact with mana cost {0} or {1} to the battlefield: its mana cost, not
// its mana value, so no {X}{X} and no card without a mana cost (report
// 01a23e82).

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
                filter: &Filter::And(&[
                    Filter::ARTIFACT,
                    Filter::Or(&[
                        Filter::ManaCostIs(&mana!("{0}")),
                        Filter::ManaCostIs(&mana!("{1}")),
                    ]),
                ]),
                finds: &[Find::BATTLEFIELD],
                optional: false,
            }]
        ),
    ],
);
