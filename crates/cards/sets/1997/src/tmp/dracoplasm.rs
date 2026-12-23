//! Dracoplasm — {U}{R} — Creature — Shapeshifter
//! Oracle: Flying
//! Oracle: As this creature enters, sacrifice any number of creatures. This creature's power becomes the total power of those creatures and its toughness becomes their total toughness.
//! Oracle: {R}: This creature gets +1/+0 until end of turn.
//! Set: TPR #208 — Tempest Remastered | Scryfall ID: 5dc9a21b-0935-4526-a0b0-9a85d0613e44 | Oracle ID: 3155c833-8170-4166-8f47-c3c1fad1575a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURES_GIVEN: EntryCards = EntryCards {
    from: EntryFrom::Battlefield,
    filter: &Filter::CREATURE,
    count: EntryCount::UpTo(255),
    deed: EntryDeed::Sacrifice,
    reward: EntryReward::TotalSize,
};

card!(
    index = index::DRACOPLASM,
    oracle_id = "3155c833-8170-4166-8f47-c3c1fad1575a",
    scryfall_id = "5dc9a21b-0935-4526-a0b0-9a85d0613e44",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Dracoplasm",
        mana_cost = mana!("{U}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[activated!(
        cost!("{R}"),
        &[Effect::PumpFilter {
            filter: &Filter::This,
            controlled_by: None,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }]
    ),],
);
