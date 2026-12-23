//! Magewright's Stone — {2} — Artifact
//! Oracle: {1}, {T}: Untap target creature that has an activated ability with {T} in its cost.
//! Set: DIS #162 — Dissension | Scryfall ID: d27e8442-91ce-4106-bfc6-a1f6e0e34c2d | Oracle ID: 9e500094-c430-4c10-89cc-97f4f18b08bc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static TAPS_ITSELF: Filter = Filter::And(&[Filter::CREATURE, Filter::Is(Trait::TapAbility)]);

card!(
    index = index::MAGEWRIGHT_S_STONE,
    oracle_id = "9e500094-c430-4c10-89cc-97f4f18b08bc",
    scryfall_id = "d27e8442-91ce-4106-bfc6-a1f6e0e34c2d",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Magewright's Stone",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{1}", TapSelf),
        &[Effect::UntapTarget],
        target = Some(TargetSpec::Object(&TAPS_ITSELF))
    ),],
);
