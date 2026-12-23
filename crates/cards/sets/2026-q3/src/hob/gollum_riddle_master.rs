//! Gollum, Riddle Master — {1}{B} — Legendary Creature — Halfling Horror
//! Oracle: As Gollum enters, choose odd or even. (Zero is even.)
//! Oracle: Whenever an opponent casts a spell with mana value of the chosen quality, choose one that hasn't been chosen —
//! Oracle: • Put a +1/+1 counter on Gollum.
//! Oracle: • Each opponent loses 2 life and you gain 2 life.
//! Oracle: • Draw a card.
//! Set: HOB #70 — The Hobbit | Scryfall ID: bbdc7e37-c65a-497a-92b7-a30a6e369c71 | Oracle ID: 514b451b-814d-45fb-a2ba-8fe6f0bdad60
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ODD_SPELL: Filter = Filter::And(&[
    Filter::ManaValueParity { odd: true },
    Filter::ControlledByOpponent,
]);
static EVEN_SPELL: Filter = Filter::And(&[
    Filter::ManaValueParity { odd: false },
    Filter::ControlledByOpponent,
]);
/// Said once for each quality; only the ability of the chosen one ever
/// triggers, so its choices are the ones that count as made.
static RIDDLES: &[SpellMode] = &[
    mode!(&[Effect::AddCounter {
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(1)
    }]),
    mode!(&[
        Effect::LoseLife {
            amount: Amount::Fixed(2),
            target: PlayerRel::EachOpponent
        },
        Effect::gain_life(2)
    ]),
    mode!(&[Effect::draw(1)]),
];

card!(
    index = index::GOLLUM_RIDDLE_MASTER,
    oracle_id = "514b451b-814d-45fb-a2ba-8fe6f0bdad60",
    scryfall_id = "bbdc7e37-c65a-497a-92b7-a30a6e369c71",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Gollum, Riddle Master",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HALFLING, subtypes::creature::HORROR],
        power = Some(3),
        toughness = Some(1),
        enter_modifiers = &[EnterModifier::ChooseMode(&["Odd", "Even"])]
    )],
    abilities = &[
        modal_triggered!(
            Trigger::SpellCast(&ODD_SPELL),
            RIDDLES,
            restriction = ModalRestriction::OncePerPermanent,
            condition = Some(Condition::ChosenMode(0))
        ),
        modal_triggered!(
            Trigger::SpellCast(&EVEN_SPELL),
            RIDDLES,
            restriction = ModalRestriction::OncePerPermanent,
            condition = Some(Condition::ChosenMode(1))
        )
    ],
);
