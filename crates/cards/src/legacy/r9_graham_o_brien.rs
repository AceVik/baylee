//! Graham O'Brien as rules revision 9 holds it: a card cast from another
//! player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::GRAHAM_O_BRIEN,
    oracle_id = "7986908d-8af2-465a-8597-26e92ca2f1c9",
    scryfall_id = "3467d66e-1a81-40d6-945a-f2c679d214d1",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::DoctorsCompanion,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Graham O'Brien",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::PILOT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::CreateToken {
            token: &generated_tokens::FOOD
        }]
    ),],
);
