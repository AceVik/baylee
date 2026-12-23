//! Nelly Borca, Impulsive Accuser — {2}{R}{W} — Legendary Creature — Human Detective
//! Oracle: Vigilance
//! Oracle: Whenever Nelly Borca attacks, suspect target creature. Then goad all suspected creatures. (A suspected creature has menace and can't block.)
//! Oracle: Whenever one or more creatures an opponent controls deal combat damage to one or more of your opponents, you and the controller of those creatures each draw a card.
//! Set: MKC #4 — Murders at Karlov Manor Commander | Scryfall ID: 2ef59aa9-f5e1-413a-869b-d287db95efd0 | Oracle ID: 7ef5b2b6-86da-4e4a-9456-dcbb878936c4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SUSPECTS: Filter = Filter::And(&[Filter::CREATURE, Filter::Suspected]);

card!(
    index = index::NELLY_BORCA_IMPULSIVE_ACCUSER,
    oracle_id = "7ef5b2b6-86da-4e4a-9456-dcbb878936c4",
    scryfall_id = "2ef59aa9-f5e1-413a-869b-d287db95efd0",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nelly Borca, Impulsive Accuser",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DETECTIVE],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::Suspect {
                    target: TargetSpec::Object(&Filter::CREATURE)
                },
                Effect::GoadAll {
                    filter: &SUSPECTS,
                    controlled_by: None
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::DamageAtOnce {
                source: &Filter::OPPONENT_CREATURE,
                to: DealtTo::Player(PlayerRel::EachOpponent),
                combat: Some(true),
                once: OncePer::SourceController
            },
            &[
                Effect::DrawCards {
                    amount: Amount::Fixed(1)
                },
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::EventPlayer
                },
            ]
        ),
    ],
);
