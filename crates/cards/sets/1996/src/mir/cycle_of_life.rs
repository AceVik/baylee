//! Cycle of Life — {1}{G}{G} — Enchantment
//! Oracle: Return this enchantment to its owner's hand: Target creature you cast this turn has base power and toughness 0/1 until your next upkeep. At the beginning of your next upkeep, put a +1/+1 counter on that creature.
//! Set: MIR #211 — Mirage | Scryfall ID: 49b53861-97aa-4fff-9526-7d496d1717a4 | Oracle ID: 5941374b-eeb8-4d0e-9367-f7f0f8b79739
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CAST_THIS_TURN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::WasCastByYou,
    Filter::EnteredThisTurn,
]);

card!(
    index = index::CYCLE_OF_LIFE,
    oracle_id = "5941374b-eeb8-4d0e-9367-f7f0f8b79739",
    scryfall_id = "49b53861-97aa-4fff-9526-7d496d1717a4",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cycle of Life",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!(ReturnSelfToHand),
        &[
            Effect::ModifyTargets {
                modifier: Modifier::SetPT(0, 1),
                duration: Duration::UntilYourNextUpkeep
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::Upkeep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::FirstTarget,
                effects: &[Effect::AddCounterFilter {
                    filter: &Filter::Reference,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }]
            },
        ],
        target = Some(TargetSpec::Object(&CAST_THIS_TURN))
    )],
);
