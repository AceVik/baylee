//! Determined Iteration as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static POPULATE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::IsToken, Filter::ControlledByYou]);

card!(
    index = index::DETERMINED_ITERATION,
    oracle_id = "e4ed7935-0263-4cde-8118-ac18fffce3ef",
    scryfall_id = "d95490fe-44f2-4f83-b587-b0df402d38ed",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Determined Iteration",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[Effect::ChooseAndCreateTokenCopy {
            filter: &POPULATE1,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::SacrificeAtNextEndStep
        }]
    ),],
);
