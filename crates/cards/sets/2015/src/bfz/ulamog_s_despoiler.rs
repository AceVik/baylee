//! Ulamog's Despoiler — {6} — Creature — Eldrazi Processor
//! Oracle: As this creature enters, you may put two cards your opponents own from exile into their owners' graveyards. If you do, this creature enters with four +1/+1 counters on it.
//! Set: BFZ #16 — Battle for Zendikar | Scryfall ID: 55b6b7f0-d7fc-46b6-99ff-ba8206ecd628 | Oracle ID: e0457123-7ba1-44fa-8e0d-6f1f17534b29
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TWO_PROCESSED: EntryCards = EntryCards {
    from: EntryFrom::OpponentsExile,
    filter: &Filter::Any,
    count: EntryCount::AllOrNone(2),
    deed: EntryDeed::IntoGraveyard,
    reward: EntryReward::Counters {
        kind: CounterKind::P1P1,
        amount: 4,
        or_if: None,
    },
};

card!(
    index = index::ULAMOG_S_DESPOILER,
    oracle_id = "e0457123-7ba1-44fa-8e0d-6f1f17534b29",
    scryfall_id = "55b6b7f0-d7fc-46b6-99ff-ba8206ecd628",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ulamog's Despoiler",
        mana_cost = mana!("{6}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELDRAZI, subtypes::creature::PROCESSOR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[],
);
