//! Promise of Tomorrow before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PROMISE_OF_TOMORROW,
    oracle_id = "26c22894-10e5-48f1-a32a-a7f1f3f7e12e",
    scryfall_id = "0ccffa9d-8896-4364-bc5c-37592d2714f9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Promise of Tomorrow",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::YOUR_CREATURE),
            &[Effect::exile_linked(TargetSpec::EventObject)]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::SacrificeSelf, Effect::ReturnLinkedToBattlefield],
            condition = Some(Condition::ControlCountAtMost(&Filter::YOUR_CREATURE, 0))
        ),
    ],
);
