//! Forum Familiar as rules revision 2 holds it: its +1/+1 counter line followed
//! the ability's target instead of going on the card itself. The reader has
//! written the source since Nurturing Pixie's rule (06.12.2026); this file was
//! not regenerated until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::ControlledByYou, Filter::Another]);

card!(
    index = index::FORUM_FAMILIAR,
    oracle_id = "7ea0012b-b90b-43d6-bb5b-e4e92452bea7",
    scryfall_id = "b06a243d-acc8-42cd-926c-98a4cc96ab21",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Forum Familiar",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(1),
        toughness = Some(1),
        disguise = Some(mana!("{1}{W}")),
    ),],
    abilities = &[triggered!(
        Trigger::TurnedFaceUp,
        &[
            Effect::bounce(TargetSpec::Object(&TARGET1)),
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
