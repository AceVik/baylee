//! Skophos Maze-Warden — {3}{R} — Creature — Minotaur Warrior
//! Oracle: {1}: This creature gets +1/-1 until end of turn.
//! Oracle: Whenever another creature becomes the target of an ability of a land you control named Labyrinth of Skophos, you may have this creature fight that creature. (Each deals damage equal to its power to the other.)
//! Set: THB #153 — Theros Beyond Death | Scryfall ID: 0f470a7b-63ef-4efa-855e-f8a3ce1ab534 | Oracle ID: 7d9b7fca-9514-4aea-be51-b6c8debb3de4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);
static YOUR_LABYRINTH: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::Named("Labyrinth of Skophos"),
]);

card!(
    index = index::SKOPHOS_MAZE_WARDEN,
    oracle_id = "7d9b7fca-9514-4aea-be51-b6c8debb3de4",
    scryfall_id = "0f470a7b-63ef-4efa-855e-f8a3ce1ab534",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Skophos Maze-Warden",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MINOTAUR, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        activated!(
            cost!("{1}"),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::NegXFixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        triggered!(
            Trigger::BecomesTargetEx {
                target: Some(&OTHER_CREATURE),
                you: false,
                any_player: false,
                source: TargetSourceKind::AbilityMatching(&YOUR_LABYRINTH),
                source_controller: None,
                first_time_each_turn: false
            },
            &[Effect::MayDo {
                effects: &[Effect::Fight {
                    fighter: TargetSlot::This,
                    foe: TargetSlot::EventObject
                }]
            }]
        ),
    ],
);
