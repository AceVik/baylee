//! Lady Loki, Agent of Chaos — {5}{R} — Legendary Creature — God Sorcerer Villain
//! Oracle: Whenever you cast your first instant, sorcery, or Villain spell each turn, exile it, then exile cards from the top of your library until you exile a nonland card. Lady Loki deals damage to each opponent equal to the difference between that spell's mana value and that nonland card's mana value. You may cast that card without paying its mana cost.
//! Set: MSC #54 — Marvel Super Heroes Commander | Scryfall ID: 44ac85d4-0429-4813-b7fe-eed1f6575b7d | Oracle ID: 6efae65b-5ae5-4f62-97e7-cd4d1249fa9e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static INSTANT_SORCERY_OR_VILLAIN: Filter = Filter::Or(&[
    Filter::HasType(TypeSet::INSTANT),
    Filter::HasType(TypeSet::SORCERY),
    Filter::HasSubtype(subtypes::creature::VILLAIN),
]);

static YOUR_FIRST_EACH_TURN: Filter = Filter::And(&[
    Filter::ControlledByYou,
    INSTANT_SORCERY_OR_VILLAIN,
    Filter::FirstMatchingSpellThisTurn(&INSTANT_SORCERY_OR_VILLAIN),
]);

card!(
    index = index::LADY_LOKI_AGENT_OF_CHAOS,
    oracle_id = "6efae65b-5ae5-4f62-97e7-cd4d1249fa9e",
    scryfall_id = "44ac85d4-0429-4813-b7fe-eed1f6575b7d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lady Loki, Agent of Chaos",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::GOD,
            subtypes::creature::SORCERER,
            subtypes::creature::VILLAIN
        ],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&YOUR_FIRST_EACH_TURN),
        &[
            Effect::exile(TargetSpec::EventObject),
            Effect::CaptureAffected {
                // The loop gives the event back to the spell once the nonland
                // card is found. Lands have mana value 0, so what is
                // remembered adds up to the nonland card's.
                first: &[Effect::ForEachPlayer {
                    players: PlayerRel::You,
                    effects: &[Effect::RevealUntilThen {
                        library: PlayerRel::You,
                        filter: &Filter::NONLAND,
                        count: Amount::Fixed(1),
                        max_revealed: None,
                        exile_while_revealing: true,
                        found: RevealUntilFound::Exile,
                        rest: RevealUntilRest::Exile,
                        then: &[]
                    }]
                }],
                then: &[Effect::IfCondition {
                    condition: Condition::RememberedMatches(&Filter::NONLAND),
                    then: &[
                        Effect::DealDamage {
                            amount: Amount::Sum {
                                left: &Amount::Difference {
                                    left: &Amount::EventManaValue,
                                    right: &Amount::RememberedManaValue
                                },
                                right: &Amount::Difference {
                                    left: &Amount::RememberedManaValue,
                                    right: &Amount::EventManaValue
                                }
                            },
                            target: TargetSpec::Player(PlayerRel::EachOpponent)
                        },
                        Effect::ForEachRemembered {
                            filter: &Filter::NONLAND,
                            effects: &[Effect::Play {
                                source: PlaySource::Subject(TargetSpec::EventObject),
                                filter: &Filter::Any,
                                controller: PlayerRel::You,
                                count: PlayCount::One,
                                cost: PlayCostMode::WithoutPayingManaCost,
                                cast_only: true,
                                copy: false,
                                exile_instead_of_graveyard: false,
                                optional: true
                            }]
                        }
                    ],
                    otherwise: &[]
                }]
            }
        ]
    ),],
);
