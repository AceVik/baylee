//! Kaito, Bane of Nightmares — {2}{U}{B} — Legendary Planeswalker — Kaito
//! Oracle: Ninjutsu {1}{U}{B} ({1}{U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
//! Oracle: During your turn, as long as Kaito has one or more loyalty counters on him, he's a 3/4 Ninja creature and has hexproof.
//! Oracle: +1: You get an emblem with "Ninjas you control get +1/+1."
//! Oracle: 0: Surveil 2. Then draw a card for each opponent who lost life this turn.
//! Oracle: −2: Tap target creature. Put two stun counters on it.
//! Set: DSK #220 — Duskmourn: House of Horror | Scryfall ID: 55a14f30-4ff9-4472-90a6-c3139f1c18e5 | Oracle ID: fa43077b-5d8b-4fb1-8dda-2a9185e6715e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "During your turn, as long as Kaito has one or more loyalty counters on
/// him".
const STALKING: Condition = Condition::All(&[
    Condition::YourTurn,
    Condition::SourceMatches(&Filter::HasCounter(CounterKind::Loyalty)),
]);

card!(
    index = index::KAITO_BANE_OF_NIGHTMARES,
    oracle_id = "fa43077b-5d8b-4fb1-8dda-2a9185e6715e",
    scryfall_id = "55a14f30-4ff9-4472-90a6-c3139f1c18e5",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kaito, Bane of Nightmares",
        mana_cost = mana!("{2}{U}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::KAITO],
        loyalty = Some(4),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{U}{B}", ReturnUnblockedAttacker),
            &[Effect::PutNinjutsuOntoBattlefield],
            zone = ActivationZone::Hand,
            condition = Some(Condition::InCombatAfterBlockers)
        ),
        // He stops being a planeswalker (CR 205.1a) and keeps his loyalty
        // abilities.
        static_ability!(
            Filter::This,
            Modifier::BecomeOnly {
                types: TypeSet::CREATURE,
                subtypes: &[subtypes::creature::NINJA]
            },
            condition = Some(STALKING)
        ),
        static_ability!(
            Filter::This,
            Modifier::SetPT(3, 4),
            condition = Some(STALKING)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = Some(STALKING)
        ),
        loyalty!(
            1,
            &[Effect::CreateEmblem {
                abilities: &[static_ability!(
                    Filter::And(&[
                        Filter::ControlledByYou,
                        Filter::HasSubtype(subtypes::creature::NINJA)
                    ]),
                    Modifier::ModifyPT(1, 1)
                )]
            }]
        ),
        loyalty!(
            0,
            &[
                Effect::Surveil {
                    amount: Amount::Fixed(2)
                },
                Effect::DrawCards {
                    amount: Amount::PlayersWhoLostLifeThisTurn(PlayerRel::EachOpponent)
                }
            ]
        ),
        loyalty!(
            -2,
            &[
                Effect::TapTarget,
                Effect::AddCounter {
                    kind: CounterKind::Stun,
                    amount: Amount::Fixed(2)
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
