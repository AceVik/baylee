//! Font of Agonies — {B} — Enchantment
//! Oracle: Whenever you pay life, put that many blood counters on this enchantment.
//! Oracle: {1}{B}, Remove four blood counters from this enchantment: Destroy target creature.
//! Set: RNA #74 — Ravnica Allegiance | Scryfall ID: d7c02aec-4a89-4ccc-8525-6f979c10d799 | Oracle ID: ab44c6fe-6a66-42f0-9e75-8b25641e1f13
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FONT_OF_AGONIES,
    oracle_id = "ab44c6fe-6a66-42f0-9e75-8b25641e1f13",
    scryfall_id = "d7c02aec-4a89-4ccc-8525-6f979c10d799",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Font of Agonies",
        mana_cost = mana!("{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::PaysLife(PlayerRel::You),
            &[Effect::AddCounterSource {
                kind: counters::BLOOD,
                amount: Amount::EventAmount
            }]
        ),
        activated!(
            cost!(
                "{1}{B}",
                RemoveCounterSelf {
                    kind: counters::BLOOD,
                    n: 4
                }
            ),
            &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
    ],
);
