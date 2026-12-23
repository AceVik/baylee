//! Hellkite Hatchling — {2}{R}{G} — Creature — Dragon
//! Oracle: Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
//! Oracle: This creature has flying and trample if it devoured a creature.
//! Set: PCA #95 — Planechase Anthology | Scryfall ID: 08902c09-a1d9-4a63-9b6d-93a9878ec060 | Oracle ID: 17b1094f-be67-465c-a91e-4010113bb352
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HELLKITE_HATCHLING,
    oracle_id = "17b1094f-be67-465c-a91e-4010113bb352",
    scryfall_id = "08902c09-a1d9-4a63-9b6d-93a9878ec060",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::DEVOUR,
    faces = &[face!(
        name = "Hellkite Hatchling",
        mana_cost = mana!("{2}{R}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(2),
        toughness = Some(2),
        enter_modifiers = &[EnterModifier::devour(1)],
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::AddKeyword(KeywordSet::FLYING.union(KeywordSet::TRAMPLE)),
        condition = Some(Condition::AmountAtLeast(Amount::EntrySacrifices, 1))
    ),],
);
