//! Volrath's Laboratory — {5} — Artifact
//! Oracle: As this artifact enters, choose a color and a creature type.
//! Oracle: {5}, {T}: Create a 2/2 creature token of the chosen color and type.
//! Set: TPR #234 — Tempest Remastered | Scryfall ID: aa9b2bbd-0458-4ee8-8992-843169c2b137 | Oracle ID: f2a6e26c-6bd6-4fca-ba9f-d52d01fc03ef
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::VOLRATH_S_LABORATORY,
    oracle_id = "f2a6e26c-6bd6-4fca-ba9f-d52d01fc03ef",
    scryfall_id = "aa9b2bbd-0458-4ee8-8992-843169c2b137",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Volrath's Laboratory",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{5}", TapSelf),
        &[Effect::CreateTokenOfChosen {
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2)
        }]
    ),],
);
