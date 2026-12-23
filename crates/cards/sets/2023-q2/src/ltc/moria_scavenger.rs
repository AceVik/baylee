//! Moria Scavenger — {1}{B}{R} — Creature — Orc Rogue
//! Oracle: Deathtouch, haste
//! Oracle: {T}, Discard a card: Draw a card. If the discarded card was a creature card, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
//! Set: LTC #63 — Tales of Middle-earth Commander | Scryfall ID: ea926187-ac8e-4197-8fd4-ac6b8d818d83 | Oracle ID: a598e824-ad8e-4947-896b-70c5275b615a
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MORIA_SCAVENGER,
    oracle_id = "a598e824-ad8e-4947-896b-70c5275b615a",
    scryfall_id = "ea926187-ac8e-4197-8fd4-ac6b8d818d83",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    keywords = KeywordSet::DEATHTOUCH.union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Moria Scavenger",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ORC, subtypes::creature::ROGUE],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[activated!(
        cost!(TapSelf, Discard(&Filter::Any)),
        &[
            Effect::draw(1),
            Effect::IfCondition {
                condition: Condition::DiscardedForCost(&Filter::CREATURE),
                then: &[Effect::Amass {
                    token: &generated_tokens::ORC_ARMY_0_0_BLACK,
                    subtype: subtypes::creature::ORC,
                    amount: Amount::Fixed(1)
                }],
                otherwise: &[]
            }
        ]
    ),],
);
