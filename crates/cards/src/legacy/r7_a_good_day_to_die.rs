//! A Good Day to Die as rules revision 7 holds it: its target had to be the
//! player's own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::A_GOOD_DAY_TO_DIE,
    oracle_id = "4c4559a5-a7a4-4a40-8a8f-e7375c741748",
    scryfall_id = "e2b350b2-0eda-4c2b-b9d6-b58ab4848545",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "A Good Day to Die",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Dies(&Filter::This),
                    watch: TriggerRemember::FirstTarget,
                    duration: DelayedDuration::OneShotThisTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::draw(1)]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
