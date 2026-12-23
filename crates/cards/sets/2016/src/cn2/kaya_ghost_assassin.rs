//! Kaya, Ghost Assassin — {2}{W}{B} — Legendary Planeswalker — Kaya
//! Oracle: 0: Exile Kaya or up to one target creature. Return that card to the battlefield under its owner's control at the beginning of your next upkeep. You lose 2 life.
//! Oracle: −1: Each opponent loses 2 life and you gain 2 life.
//! Oracle: −2: Each opponent discards a card and you draw a card.
//! Set: CN2 #75 — Conspiracy: Take the Crown | Scryfall ID: e969921c-251a-4469-9578-e243d37dc9a7 | Oracle ID: 5e4c81b9-a31e-45e6-983f-30f11b8a05c0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KAYA_GHOST_ASSASSIN,
    oracle_id = "5e4c81b9-a31e-45e6-983f-30f11b8a05c0",
    scryfall_id = "e969921c-251a-4469-9578-e243d37dc9a7",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kaya, Ghost Assassin",
        mana_cost = mana!("{2}{W}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::KAYA],
        loyalty = Some(5),
    ),],
    abilities = &[
        loyalty!(
            0,
            &[
                Effect::ChooseOne {
                    choices: &[
                        Effect::ExileSource,
                        Effect::exile(TargetSpec::Object(&Filter::CREATURE)),
                    ]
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
                    remember: TriggerRemember::EachExiledThisWay,
                    effects: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                },
                Effect::LoseLife {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::You
                },
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        loyalty!(
            -1,
            &[
                Effect::LoseLife {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::EachOpponent
                },
                Effect::GainLife {
                    amount: Amount::Fixed(2)
                },
            ]
        ),
        loyalty!(
            -2,
            &[
                Effect::DiscardForPlayers {
                    who: PlayerRel::EachOpponent,
                    count: 1
                },
                Effect::draw(1),
            ]
        ),
    ],
);
