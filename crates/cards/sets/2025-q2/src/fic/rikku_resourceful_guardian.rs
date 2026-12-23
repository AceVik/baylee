//! Rikku, Resourceful Guardian — {2}{U} — Legendary Creature — Human Artificer
//! Oracle: Whenever you put one or more counters on a creature, until end of turn, that creature can't be blocked by creatures your opponents control.
//! Oracle: Steal — {1}, {T}: Move a counter from target creature an opponent controls onto target creature you control. Activate only as a sorcery.
//! Set: FIC #468 — Final Fantasy Commander | Scryfall ID: b62cd4af-7d7a-4b0b-b2d6-2086281c7b21 | Oracle ID: 81ba75af-eddc-4344-befb-419ebfb855a3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OPPONENTS_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByOpponent]);

card!(
    index = index::RIKKU_RESOURCEFUL_GUARDIAN,
    oracle_id = "81ba75af-eddc-4344-befb-419ebfb855a3",
    scryfall_id = "b62cd4af-7d7a-4b0b-b2d6-2086281c7b21",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rikku, Resourceful Guardian",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(3)
    )],
    abilities = &[
        triggered!(
            Trigger::CountersPut {
                by: PlayerRel::You,
                filter: &Filter::CREATURE
            },
            &[Effect::AddTempModifier {
                target: TargetSpec::EventObject,
                modifier: Modifier::CantBeBlockedBy(&OPPONENTS_CREATURE),
                duration: Duration::UntilEndOfTurn
            }]
        ),
        activated!(
            cost!("{1}", TapSelf),
            &[Effect::MoveCounter {
                from: TargetSlot::First,
                to: TargetSlot::Second,
                kind: None
            }],
            target = Some(TargetSpec::Object(&OPPONENTS_CREATURE)),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
            timing = ActivationTiming::SorcerySpeed
        )
    ],
);
