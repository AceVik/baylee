//! Twinning Glass — {4} — Artifact
//! Oracle: {1}, {T}: You may cast a spell from your hand without paying its mana cost if it has the same name as a spell that was cast this turn.
//! Set: LRW #264 — Lorwyn | Scryfall ID: e0138c42-77ea-45f0-b2ca-cda03f3f50d1 | Oracle ID: 907baed5-499b-4f20-bbb9-8f5bead37c30
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CAST_ALREADY: Filter = Filter::Shares(Shared::Name, SharedWith::SpellThisTurn);

card!(
    index = index::TWINNING_GLASS,
    oracle_id = "907baed5-499b-4f20-bbb9-8f5bead37c30",
    scryfall_id = "e0138c42-77ea-45f0-b2ca-cda03f3f50d1",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Twinning Glass",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{1}", TapSelf),
        &[Effect::Play {
            source: PlaySource::Zone {
                zone: ZoneRef::Hand,
                owner: PlayerRel::You
            },
            filter: &CAST_ALREADY,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: false,
            optional: true
        }]
    ),],
);
