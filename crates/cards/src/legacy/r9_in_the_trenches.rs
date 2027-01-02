//! In the Trenches as rules revision 9 holds it: "activate only once" is an
//! exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::NONLAND, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::IN_THE_TRENCHES,
    oracle_id = "1612a08f-fc1f-45cf-ae03-5f021a46869d",
    scryfall_id = "71ff86e9-1ce6-43cc-8135-f2adb1b6c5a7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "In the Trenches",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(1, 1)),
        activated!(
            cost!("{5}{W}"),
            &[Effect::exile_until(
                TargetSpec::Object(&TARGET1),
                ExileUntil::SourceLeavesBattlefield
            )],
            timing = ActivationTiming::SorcerySpeed,
            target = Some(TargetSpec::Object(&TARGET1)),
            limit = ActivationLimit::Exhaust
        ),
    ],
);
