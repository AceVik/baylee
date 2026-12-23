//! Sift Through Sands as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("The Unspeakable");

static COUNT2: Filter = Filter::Named("Peer Through Depths");

static COUNT3: Filter = Filter::Named("Reach Through Mists");

card!(
    index = index::SIFT_THROUGH_SANDS,
    oracle_id = "4f5978a6-40c2-49df-8277-48a6d4f6f23e",
    scryfall_id = "c1fd8a97-1c97-45fe-8c06-013a1f528919",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sift Through Sands",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[spell!(&[
        Effect::draw(2),
        Effect::DiscardForPlayers {
            who: PlayerRel::You,
            count: 1
        },
        Effect::IfCondition {
            condition: Condition::All(&[
                Condition::AmountCompare {
                    left: &Amount::SpellsCastMatchingThisTurn {
                        filter: &COUNT2,
                        caster: PlayerRel::You
                    },
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1)
                },
                Condition::AmountCompare {
                    left: &Amount::SpellsCastMatchingThisTurn {
                        filter: &COUNT3,
                        caster: PlayerRel::You
                    },
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1)
                }
            ]),
            then: &[Effect::SearchLibrary {
                filter: &SEARCH1,
                finds: &[Find::BATTLEFIELD],
                optional: true
            }],
            otherwise: &[]
        }
    ]),],
);
