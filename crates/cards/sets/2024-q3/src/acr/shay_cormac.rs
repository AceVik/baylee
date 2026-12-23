//! Shay Cormac — {W}{B} — Legendary Creature — Human Knight Rogue
//! Oracle: {1}: Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward until end of turn.
//! Oracle: Whenever a creature an opponent controls becomes the target of a spell or ability you control, put a bounty counter on that creature.
//! Oracle: Whenever a creature with a bounty counter on it dies, put two +1/+1 counters on Shay Cormac.
//! Set: ACR #65 — Assassin's Creed | Scryfall ID: 42ca7f13-df00-4904-a7be-44f94272bfee | Oracle ID: 95892392-2ed3-4c1a-bbaa-4083f526769c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::counters;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SHAY_CORMAC,
    oracle_id = "95892392-2ed3-4c1a-bbaa-4083f526769c",
    scryfall_id = "42ca7f13-df00-4904-a7be-44f94272bfee",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shay Cormac",
        mana_cost = mana!("{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::KNIGHT,
            subtypes::creature::ROGUE
        ],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        activated!(
            cost!("{1}"),
            &[
                Effect::continuous(
                    &Filter::ControlledByOpponent,
                    Modifier::RemoveKeyword(
                        KeywordSet::HEXPROOF
                            .union(KeywordSet::INDESTRUCTIBLE)
                            .union(KeywordSet::SHROUD)
                    ),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::ControlledByOpponent,
                    Modifier::LoseKind(LostKind::HexproofFrom),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::ControlledByOpponent,
                    Modifier::LoseKind(LostKind::Protection),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::ControlledByOpponent,
                    Modifier::LoseKind(LostKind::Ward),
                    Duration::UntilEndOfTurn
                ),
            ]
        ),
        triggered!(
            Trigger::BecomesTargetEx {
                target: Some(&Filter::OPPONENT_CREATURE),
                you: false,
                any_player: false,
                source: TargetSourceKind::SpellOrAbility,
                source_controller: Some(PlayerRel::You),
                first_time_each_turn: false
            },
            &[Effect::AddCounter {
                kind: counters::BOUNTY,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::EventObject))
        ),
        triggered!(
            Trigger::Dies(&Filter::And(&[
                Filter::CREATURE,
                Filter::CountersAtLeast(counters::BOUNTY, 1)
            ])),
            &[Effect::AddCounterSource {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            }]
        ),
    ],
);
