//! Arsenal Thresher — {2}{W/B}{U} — Artifact Creature — Construct
//! Oracle: As this creature enters, you may reveal any number of other artifact cards from your hand. This creature enters with a +1/+1 counter on it for each card revealed this way.
//! Set: HOP #96 — Planechase | Scryfall ID: 166fd2e7-8330-447b-889f-8d457d0128aa | Oracle ID: 76bdc626-f51b-420a-ac5c-5ab33772fabe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ARTIFACTS_SHOWN: EntryCards = EntryCards {
    from: EntryFrom::Hand,
    filter: &Filter::ARTIFACT,
    count: EntryCount::UpTo(255),
    deed: EntryDeed::Reveal,
    reward: EntryReward::CounterEach(CounterKind::P1P1),
};

card!(
    index = index::ARSENAL_THRESHER,
    oracle_id = "76bdc626-f51b-420a-ac5c-5ab33772fabe",
    scryfall_id = "166fd2e7-8330-447b-889f-8d457d0128aa",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Arsenal Thresher",
        mana_cost = mana!("{2}{W/B}{U}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[],
);
