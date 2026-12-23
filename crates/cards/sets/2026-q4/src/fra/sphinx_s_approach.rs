//! Sphinx's Approach — {1}{U}{U} — Instant
//! Oracle: Draw two cards. Then you may exile this spell and four cards named Sphinx's Approach from your graveyard. If you do, search your library for a Sphinx creature card, put it onto the battlefield, then shuffle.
//! Oracle: A deck can have any number of cards named Sphinx's Approach.
//! Set: FRA #41 — Reality Fracture | Scryfall ID: f49be090-c745-40e5-bc1c-605b8d98acdf | Oracle ID: 48b1ac27-430f-4fd9-a71b-6ad125c57fe3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NAMESAKE: Filter = Filter::Named("Sphinx's Approach");
static SPHINX: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::SPHINX),
]);

card!(
    index = index::SPHINX_S_APPROACH,
    oracle_id = "48b1ac27-430f-4fd9-a71b-6ad125c57fe3",
    scryfall_id = "f49be090-c745-40e5-bc1c-605b8d98acdf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    copies = CopyLimit::Any,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sphinx's Approach",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::INSTANT
    )],
    abilities = &[spell!(&[
        Effect::draw(2),
        Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!(
                ExileFromGraveyard(&NAMESAKE),
                ExileFromGraveyard(&NAMESAKE),
                ExileFromGraveyard(&NAMESAKE),
                ExileFromGraveyard(&NAMESAKE)
            ),
            paid: &[
                Effect::ExileSource,
                Effect::SearchLibrary {
                    filter: &SPHINX,
                    finds: &[Find::BATTLEFIELD],
                    optional: false
                }
            ],
            unpaid: &[]
        })
    ])],
);
