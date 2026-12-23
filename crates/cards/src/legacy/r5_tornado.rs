//! Tornado as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TORNADO,
    oracle_id = "dd283473-6423-4a1f-b5a3-77234cdce643",
    scryfall_id = "23f94cb6-1880-4c99-ba14-91807a6df92d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Tornado",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    coverage = Coverage::Partial(
        "Cumulative upkeep {G} and the first activation of the {2}{G} ability (no velocity counter yet, so no life to pay) are played, once each turn; later activations cost 3 life for each velocity counter, and the cost has no per-counter life payment, so with a velocity counter on Tornado the ability is not offered."
    ),
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[
                Effect::AddCounter {
                    kind: counters::AGE,
                    amount: Amount::Fixed(1),
                },
                Effect::PlayerMayPayManaEachThenElse {
                    player: PlayerRel::You,
                    each: mana!("{G}"),
                    times: Amount::CountersOnSource(counters::AGE),
                    paid: &[],
                    unpaid: &[Effect::SacrificeSelf],
                },
            ],
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield,
            ))),
        ),
        activated!(
            cost!("{2}{G}"),
            &[
                Effect::destroy(TargetSpec::Object(&Filter::Any)),
                Effect::AddCounterSource {
                    kind: counters::VELOCITY,
                    amount: Amount::Fixed(1),
                },
            ],
            target = Some(TargetSpec::Object(&Filter::Any)),
            limit = ActivationLimit::PerTurn(1),
            condition = Some(Condition::CountersOnSelfExactly(counters::VELOCITY, 0)),
        ),
    ],
);
