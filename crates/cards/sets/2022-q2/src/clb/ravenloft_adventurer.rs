//! Ravenloft Adventurer — {3}{B} — Creature — Human Rogue Assassin
//! Oracle: When this creature enters, you take the initiative.
//! Oracle: If a creature an opponent controls would die, instead exile it and put a hit counter on it.
//! Oracle: Whenever this creature attacks, if you've completed a dungeon, defending player loses 1 life for each card they own in exile with a hit counter on it.
//! Set: CLB #142 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: a5e27c36-d883-4681-8430-b4d0ad7f1df0 | Oracle ID: 1822f924-51ba-4f81-92cc-6c5d741a33f9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIRS_HIT: Filter = Filter::And(&[
    Filter::HasCounter(counters::HIT),
    Filter::OwnedBy(PlayerRel::DefendingPlayer),
]);

card!(
    index = index::RAVENLOFT_ADVENTURER,
    oracle_id = "1822f924-51ba-4f81-92cc-6c5d741a33f9",
    scryfall_id = "a5e27c36-d883-4681-8430-b4d0ad7f1df0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ravenloft Adventurer",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::ROGUE,
            subtypes::creature::ASSASSIN
        ],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::TakeInitiative(PlayerRel::You)]),
        AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyardWithRider {
            filter: &Filter::CREATURE,
            origin: Some(ZoneRef::Battlefield),
            owner: None,
            controller_lki: Some(PlayerRel::EachOpponent),
            damaged_by: DamagedByScope::Any,
            link_to_source: false,
            rider: GraveyardExileRider::CountersOnExiled {
                kind: counters::HIT,
                count: 1
            }
        }),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::LoseLife {
                amount: Amount::CountOf {
                    filter: &THEIRS_HIT,
                    zone: ZoneSel::ExileAll
                },
                target: PlayerRel::DefendingPlayer
            }],
            condition = Some(Condition::CompletedADungeon(PlayerRel::You))
        ),
    ],
);
