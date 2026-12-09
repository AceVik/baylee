//! Toxrill, the Corrosive as rules revision 0 plays it: creatures your
//! opponents control get -1/-1 for each slime counter on Toxrill, not on
//! themselves (fixed in revision 1). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTERS1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::ControlledByYou),
    Filter::CountersAtLeast(counters::SLIME, 1),
]);

static COST3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SLUG),
    Filter::ControlledByYou,
]);

card!(
    index = index::TOXRILL_THE_CORROSIVE,
    oracle_id = "c71b2325-bde6-4364-a93b-8477ffeb25d8",
    scryfall_id = "84e64f38-b1f3-47cd-8cfb-a4861369aca3",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Toxrill, the Corrosive",
        mana_cost = mana!("{5}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SLUG, subtypes::creature::HORROR],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::AddCounterFilter {
                filter: &COUNTERS1,
                kind: counters::SLIME,
                amount: Amount::Fixed(1)
            }]
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]),
            Modifier::ModifyPTByAmount {
                power: Amount::Negated(&Amount::CountersOnSource(counters::SLIME)),
                toughness: Amount::Negated(&Amount::CountersOnSource(counters::SLIME))
            }
        ),
        triggered!(
            Trigger::Dies(&TRIGGER2),
            &[Effect::CreateToken {
                token: &generated_tokens::SLUG_1_1_BLACK
            }]
        ),
        activated!(cost!("{U}{B}", Sacrifice(&COST3)), &[Effect::draw(1)]),
    ],
);
