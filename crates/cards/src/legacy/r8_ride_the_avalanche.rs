//! Ride the Avalanche before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RIDE_THE_AVALANCHE,
    oracle_id = "d49c94fa-712a-47c0-b571-4db7e064a590",
    scryfall_id = "9e32eded-f9a2-4512-b82e-64445f8df8a3",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ride the Avalanche",
        mana_cost = mana!("{G}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::continuous(
            &Filter::Any,
            Modifier::SpellsHaveFlash(None),
            Duration::UntilEndOfTurn
        ),
        Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::OnTrigger {
                trigger: &Trigger::SpellCast(&Filter::ControlledByYou),
                watch: TriggerRemember::None,
                duration: DelayedDuration::OneShotThisTurn
            },
            condition: None,
            targets: Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))),
            remember: TriggerRemember::None,
            effects: &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::EventManaValue
            }]
        }
    ]),],
);
