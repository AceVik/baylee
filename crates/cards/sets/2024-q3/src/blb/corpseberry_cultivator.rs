//! Corpseberry Cultivator — {1}{B/G}{B/G} — Creature — Squirrel Warlock
//! Oracle: At the beginning of combat on your turn, you may forage. (Exile three cards from your graveyard or sacrifice a Food.)
//! Oracle: Whenever you forage, put a +1/+1 counter on this creature.
//! Set: BLB #210 — Bloomburrow | Scryfall ID: c911a759-ed7b-452b-88a3-663478357610 | Oracle ID: 5ded56df-c7d5-4043-85df-410f47219faa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CORPSEBERRY_CULTIVATOR,
    oracle_id = "5ded56df-c7d5-4043-85df-410f47219faa",
    scryfall_id = "c911a759-ed7b-452b-88a3-663478357610",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Corpseberry Cultivator",
        mana_cost = mana!("{1}{B/G}{B/G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SQUIRREL, subtypes::creature::WARLOCK],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Forage,
                effect: &Effect::Sequence(&[])
            }]
        ),
        triggered!(
            Trigger::Performs {
                action: KeywordAction::Forage,
                who: PlayerRel::You,
                filter: &Filter::Any
            },
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
