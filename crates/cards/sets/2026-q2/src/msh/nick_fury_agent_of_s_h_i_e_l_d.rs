//! Nick Fury, Agent of S.H.I.E.L.D. — {W} — Legendary Creature — Human Spy Hero
//! Oracle: Power-up — {W}{U}{B}{R}{G}: Put two +1/+1 counters on Nick Fury, then look at the top seven cards of your library. You may put a Hero, Equipment, or Vehicle card from among them onto the battlefield. If it's a double-faced card, you may transform it. Put the rest on the bottom of your library in a random order. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
//! Set: MSH #25 — Marvel Super Heroes | Scryfall ID: 3aa6fc02-ef76-426b-accd-6c0ef88b2a5e | Oracle ID: 62916107-14c0-4516-9fed-a032b1a80e5d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static HERO_EQUIPMENT_OR_VEHICLE: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::creature::HERO),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
]);

card!(
    index = index::NICK_FURY_AGENT_OF_S_H_I_E_L_D,
    oracle_id = "62916107-14c0-4516-9fed-a032b1a80e5d",
    scryfall_id = "3aa6fc02-ef76-426b-accd-6c0ef88b2a5e",
    color_identity = ColorSet::from_slice(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green
    ]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nick Fury, Agent of S.H.I.E.L.D.",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SPY,
            subtypes::creature::HERO
        ],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{W}{U}{B}{R}{G}"),
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            },
            Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(7),
                reveal_all: false,
                reveal_chosen: false,
                filter: &HERO_EQUIPMENT_OR_VEHICLE,
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Battlefield { tapped: false },
                rest: PeekRestDest::BottomOfLibrary { random: true },
                if_picked: &[Effect::IfEventObjectMatches {
                    filter: &Filter::CanTransform,
                    then: &[Effect::MayDo {
                        effects: &[Effect::SetState {
                            subject: StateSubject::EventObject,
                            transition: StateTransition::Transform,
                            if_cant: &[]
                        }]
                    }]
                }]
            }
        ],
        limit = ActivationLimit::OncePerPermanent,
        cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
    ),],
);
