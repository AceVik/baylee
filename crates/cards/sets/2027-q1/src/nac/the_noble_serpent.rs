//! The Noble Serpent — {5}{B}{G}{U} — Legendary Creature — Serpent Noble
//! Oracle: At the beginning of your first upkeep, if The Noble Serpent is in your command zone, mill four cards.
//! Oracle: At the beginning of your end step, return target sea monster creature card from your graveyard to the battlefield. (Krakens, Leviathans, Octopuses, Serpents, and Whales are sea monsters.)
//! Set: NAC #6 — Nauctis: The Sunken Realm Commander | Scryfall ID: a1510c0a-30d8-48b3-857f-6214f5e0efaf | Oracle ID: 71112e61-a9af-47a9-9798-5bace5b2886c
// IMPLEMENTED — its index constant keeps the name the card was previewed under.

use crate::filters::SEA_MONSTER;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEA_MONSTER_CREATURE: Filter = Filter::And(&[Filter::CREATURE, SEA_MONSTER]);

card!(
    index = index::THE_IGNOBLE_SERPENT,
    oracle_id = "71112e61-a9af-47a9-9798-5bace5b2886c",
    scryfall_id = "a1510c0a-30d8-48b3-857f-6214f5e0efaf",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Noble Serpent",
        mana_cost = mana!("{5}{B}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SERPENT, subtypes::creature::NOBLE],
        power = Some(7),
        toughness = Some(9),
    ),],
    abilities = &[
        // "Your first upkeep" is the upkeep of your first turn: no effect of
        // this engine skips an upkeep or adds one.
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::Mill {
                amount: Amount::Fixed(4),
                target: PlayerRel::You
            }],
            zone = TriggerZone::Command,
            condition = Some(Condition::All(&[
                Condition::DuringYourFirstTurns(1),
                Condition::SourceInZone(ZoneRef::Command)
            ]))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&SEA_MONSTER_CREATURE, PlayerRel::You),
                owner_control: false,
                counters: None
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &SEA_MONSTER_CREATURE,
                PlayerRel::You
            )))
        ),
    ],
);
