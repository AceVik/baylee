//! Rescuer Sphinx — {2}{U}{U} — Creature — Sphinx
//! Oracle: Flying
//! Oracle: As this creature enters, you may return a nonland permanent you control to its owner's hand. If you do, this creature enters with a +1/+1 counter on it.
//! Set: CLU #95 — Ravnica: Clue Edition | Scryfall ID: 1ecd08d6-3a57-4d56-a594-9f6e60c1ba0f | Oracle ID: d4c4ad11-7e71-4ad0-aee7-58ac7b1b38f8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ONE_BACK: EntryCards = EntryCards {
    from: EntryFrom::Battlefield,
    filter: &Filter::NONLAND,
    count: EntryCount::UpTo(1),
    deed: EntryDeed::ReturnToHand,
    reward: EntryReward::Counters {
        kind: CounterKind::P1P1,
        amount: 1,
        or_if: None,
    },
};

card!(
    index = index::RESCUER_SPHINX,
    oracle_id = "d4c4ad11-7e71-4ad0-aee7-58ac7b1b38f8",
    scryfall_id = "1ecd08d6-3a57-4d56-a594-9f6e60c1ba0f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Rescuer Sphinx",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPHINX],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[],
);
