//! Nissa, Steward of Elements — {X}{G}{U} — Legendary Planeswalker — Nissa
//! Oracle: +2: Scry 2.
//! Oracle: 0: Look at the top card of your library. If it's a land card or a creature card with mana value less than or equal to the number of loyalty counters on Nissa, you may put that card onto the battlefield.
//! Oracle: −6: Untap up to two target lands you control. They become 5/5 Elemental creatures with flying and haste until end of turn. They're still lands.
//! Set: C20 #224 — Commander 2020 | Scryfall ID: 8d64871b-6ee5-426b-9828-125cb9c7746d | Oracle ID: fdb96b5c-ecac-4db3-8b9a-24f824149f91
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NISSA_STEWARD_OF_ELEMENTS,
    oracle_id = "fdb96b5c-ecac-4db3-8b9a-24f824149f91",
    scryfall_id = "8d64871b-6ee5-426b-9828-125cb9c7746d",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nissa, Steward of Elements",
        mana_cost = mana!("{X}{G}{U}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::NISSA],
        // Loyalty X is X counters as it enters (CR 306.5b).
        loyalty = Some(0),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::Loyalty,
            amount: Amount::X
        }],
    ),],
    abilities = &[
        loyalty!(2, &[Effect::scry(2)]),
        loyalty!(
            0,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: false,
                reveal_chosen: false,
                filter: &Filter::Or(&[
                    Filter::LAND,
                    Filter::And(&[
                        Filter::CREATURE,
                        Filter::CmcAtMostAmount(&Amount::CountersOnSource(CounterKind::Loyalty))
                    ])
                ]),
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Battlefield { tapped: false },
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }]
        ),
        loyalty!(
            -6,
            &[
                Effect::UntapTarget,
                Effect::ModifyTargets {
                    modifier: Modifier::AddType(TypeSet::CREATURE),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ModifyTargets {
                    modifier: Modifier::AddSubtype(subtypes::creature::ELEMENTAL),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ModifyTargets {
                    modifier: Modifier::SetPT(5, 5),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ModifyTargets {
                    modifier: Modifier::AddKeyword(KeywordSet::FLYING.union(KeywordSet::HASTE)),
                    duration: Duration::UntilEndOfTurn
                }
            ],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::YOUR_LAND), 2))
        ),
    ],
);
