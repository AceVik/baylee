//! Elephant Grass as rules revision 0 plays it.
//! The Partial definition from before its completion in revision 1, a
//! verbatim copy, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

static BLACK_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasColor(ColorSet::from_slice(&[Color::Black])),
]);
card!(
    index = index::ELEPHANT_GRASS,
    oracle_id = "53cc4b93-538d-4193-8bbb-5b73d3ce9d79",
    scryfall_id = "f4c1f5a7-0d28-43ab-9b66-937e963f42cd",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "cumulative upkeep {1} and black creatures can't attack you; the tax on nonblack creatures (pay {2} for each creature attacking you) is not played, since the only attack tax charges an attack on anyone and this one only an attack on you",
    ),
    faces = &[face!(
        name = "Elephant Grass",
        mana_cost = mana!("{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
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
                    each: mana!("{1}"),
                    times: Amount::CountersOnSource(counters::AGE),
                    paid: &[],
                    unpaid: &[Effect::SacrificeSelf],
                },
            ],
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield,
            ))),
        ),
        static_ability!(BLACK_CREATURE, Modifier::CantAttackYou),
    ],
);
