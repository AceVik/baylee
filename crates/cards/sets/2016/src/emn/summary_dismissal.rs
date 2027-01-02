//! Summary Dismissal — {2}{U}{U} — Instant
//! Oracle: Exile all other spells and counter all abilities.
//! Set: INR #88 — Innistrad Remastered | Scryfall ID: 91b51351-d4ea-4bf8-aa43-29e71cd01819 | Oracle ID: f69d65e0-4d8a-4e27-b4dd-dd8c50acb8eb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SUMMARY_DISMISSAL,
    oracle_id = "f69d65e0-4d8a-4e27-b4dd-dd8c50acb8eb",
    scryfall_id = "91b51351-d4ea-4bf8-aa43-29e71cd01819",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Summary Dismissal",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::ExileAllSpells(&Filter::Another),
        Effect::CounterAll {
            scope: CounterScope::Abilities,
            filter: &Filter::Any
        }
    ]),],
);
