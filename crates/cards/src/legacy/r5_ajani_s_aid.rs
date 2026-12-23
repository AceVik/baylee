//! Ajani's Aid as rules revision 5 holds it: its "you may" was asked twice, one
//! question inside the other. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static SEARCH1: Filter = Filter::Named("Ajani, Valiant Protector");

card!(
    index = index::AJANI_S_AID,
    oracle_id = "b3779fbe-7701-433b-afad-bebd6096a3c8",
    scryfall_id = "7026c374-0776-403b-86fd-5092677fd5c9",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ajani's Aid",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::MayDo {
                    effects: &[Effect::SearchLibraryOrGraveyard {
                        filter: &SEARCH1,
                        find: &Find::HAND
                    }]
                }]
            }]
        ),
        activated!(
            cost!(SacrificeSelf),
            &[Effect::PreventFromChosenSource {
                target: None,
                sources: &Filter::CREATURE,
                next_only: false,
                combat_only: true,
                all_but: 0,
                gain_life: false
            }]
        ),
    ],
);
