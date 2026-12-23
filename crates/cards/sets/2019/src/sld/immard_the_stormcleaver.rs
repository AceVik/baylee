//! Immard, the Stormcleaver — {1}{U}{R}{W} — Legendary Creature — Human Soldier
//! Oracle: Whenever Immard, the Stormcleaver enters or attacks, put a charge counter on it or remove one from it. When you remove a counter this way, choose one —
//! Oracle: • Immard deals 4 damage to any target.
//! Oracle: • Immard gains lifelink and indestructible until end of turn.
//! Set: SLX #14 — Universes Within | Scryfall ID: d2f60c02-55f7-4584-b68c-f23e466b3b0b | Oracle ID: 104f65d3-bedb-4dc5-a5dd-8ab9fe796af4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WHEN_YOU_REMOVE_A_COUNTER: AbilityDef = modal_triggered!(
    Trigger::Reflexive,
    &[
        mode!(
            &[Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::AnyTarget
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
        mode!(&[Effect::continuous(
            &Filter::This,
            Modifier::AddKeyword(KeywordSet::LIFELINK.union(KeywordSet::INDESTRUCTIBLE)),
            Duration::UntilEndOfTurn
        )]),
    ]
);

/// Removing one is offered only while there is one; what is not removed is
/// put (CR 608.2d).
static PUT_OR_REMOVE: &[Effect] = &[
    Effect::PlayerMayPayCostOr {
        player: PlayerRel::You,
        cost: &CostPart::RemoveAnyCounter {
            count: 1,
            kind: Some(CounterKind::Charge),
            filter: &Filter::This,
        },
        effect: &Effect::AddCounter {
            kind: CounterKind::Charge,
            amount: Amount::Fixed(1),
        },
    },
    Effect::ReflexiveModal {
        when: ReflexiveWhen::ThisWay(ThisWay::CountersRemoved(CounterKind::Charge)),
        once: true,
        ability: &WHEN_YOU_REMOVE_A_COUNTER,
    },
];

card!(
    index = index::IMMARD_THE_STORMCLEAVER,
    oracle_id = "104f65d3-bedb-4dc5-a5dd-8ab9fe796af4",
    scryfall_id = "d2f60c02-55f7-4584-b68c-f23e466b3b0b",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Immard, the Stormcleaver",
        mana_cost = mana!("{1}{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, PUT_OR_REMOVE),
        triggered!(Trigger::Attacks(&Filter::This), PUT_OR_REMOVE),
    ],
);
