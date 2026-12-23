//! Cryptic Gateway — {5} — Artifact
//! Oracle: Tap two untapped creatures you control: You may put a creature card from your hand that shares a creature type with each creature tapped this way onto the battlefield.
//! Set: DMR #218 — Dominaria Remastered | Scryfall ID: c872e2b4-3ca9-4649-b863-17c0c4065f63 | Oracle ID: abdc1c92-1434-47d3-abaa-debe047903b9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_THEIR_KIND: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Shares(Shared::CreatureType, SharedWith::TappedForCost),
]);

card!(
    index = index::CRYPTIC_GATEWAY,
    oracle_id = "abdc1c92-1434-47d3-abaa-debe047903b9",
    scryfall_id = "c872e2b4-3ca9-4649-b863-17c0c4065f63",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cryptic Gateway",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!(TapN {
            filter: &Filter::YOUR_CREATURE,
            count: 2
        }),
        &[Effect::PutFromHandOntoBattlefield {
            tapped: false,
            filter: &OF_THEIR_KIND,
            mana_value: None,
            optional: true
        }]
    ),],
);
