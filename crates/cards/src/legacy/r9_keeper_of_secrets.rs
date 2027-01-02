//! Keeper of Secrets as rules revision 9 holds it: a card cast from another
//! player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::KEEPER_OF_SECRETS,
    oracle_id = "23f86ee2-b1e3-45c2-bfd5-044919033922",
    scryfall_id = "4fe408aa-14d9-4afd-abfe-b5156c5341b7",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FIRST_STRIKE.union(KeywordSet::HASTE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Keeper of Secrets",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEMON],
        power = Some(6),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::DealDamage {
            amount: Amount::EventManaValue,
            target: TargetSpec::Player(PlayerRel::Chosen)
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
