//! Bounty of the Hunt — {3}{G}{G} — Instant
//! Oracle: You may exile a green card from your hand rather than pay this spell's mana cost.
//! Oracle: Distribute three +1/+1 counters among one, two, or three target creatures. For each +1/+1 counter you put on a creature this way, remove a +1/+1 counter from that creature at the beginning of the next cleanup step.
//! Set: ME2 #154 — Masters Edition II | Scryfall ID: 412161bf-52b9-4e43-8866-aafd28dc2189 | Oracle ID: 77a43c24-398f-42c6-a0d3-b28b33a0ce12
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static GREEN_CARD: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Green]));
static TAKE_THEM_BACK: Effect = Effect::RemoveCounters {
    subject: RemoveCounterSubject::Filter(&Filter::Reference),
    kind: Some(CounterKind::P1P1),
    count: RemoveCounterCount::Exact(Amount::Fixed(1)),
};

card!(
    index = index::BOUNTY_OF_THE_HUNT,
    oracle_id = "77a43c24-398f-42c6-a0d3-b28b33a0ce12",
    scryfall_id = "412161bf-52b9-4e43-8866-aafd28dc2189",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bounty of the Hunt",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::INSTANT,
        alternative_costs = &[AlternativeCost {
            cost: cost!(ExileFromHand(&GREEN_CARD)),
            condition: AltCondition::Always
        }],
    ),],
    abilities = &[spell!(
        &[
            Effect::PutCountersDivided {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3)
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::Cleanup,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachCounterPut(CounterKind::P1P1),
                effects: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[TAKE_THEM_BACK]
                }]
            },
        ],
        targets = Some(TargetReq {
            min: 1,
            ..TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3)
        })
    )],
);
