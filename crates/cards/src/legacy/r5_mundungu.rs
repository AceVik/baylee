//! Mundungu as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

// NOT SUPPORTED: requiring the spell's controller to pay both {1} and 1 life to prevent countering.
card!(
    index = index::MUNDUNGU,
    oracle_id = "3fb4161d-a5b9-411d-942c-2fdb039e7bde",
    scryfall_id = "d6e320ca-848b-4743-93f1-ec04ef1ce402",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Partial(
        "{T} counters target spell unless its controller pays {1}; requiring an additional 1 life payment is not yet supported"
    ),
    faces = &[face!(
        name = "Mundungu",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[Effect::PlayerMayPayOr {
            player: PlayerRel::ControllerOfTarget,
            mana: Amount::Fixed(1),
            effect: &Effect::CounterTargetSpell,
        }],
        target = Some(TargetSpec::Spell(&Filter::Any)),
    )],
);
