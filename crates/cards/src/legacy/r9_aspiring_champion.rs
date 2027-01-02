//! Aspiring Champion as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REVEAL_UNTIL1: Filter = Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]);

static COND2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DEMON),
]);

card!(
    index = index::ASPIRING_CHAMPION,
    oracle_id = "d343c116-b33a-4ed6-ad15-d7270e739b04",
    scryfall_id = "77a2d9f6-0750-403d-879f-e3a98c36c3bb",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Aspiring Champion",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ASTARTES, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::SacrificeSelfThen {
            then: &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &REVEAL_UNTIL1,
                count: Amount::Fixed(1),
                max_revealed: None,
                exile_while_revealing: false,
                found: RevealUntilFound::Battlefield {
                    tapped: false,
                    under_your_control: true
                },
                rest: RevealUntilRest::ShuffleIntoLibrary,
                then: &[Effect::IfEventObjectMatches {
                    filter: &COND2,
                    then: &[Effect::EventObjectDealsDamageEqualToPower {
                        target: TargetSpec::Player(PlayerRel::EachOpponent)
                    }]
                }]
            }]
        }]
    ),],
);
