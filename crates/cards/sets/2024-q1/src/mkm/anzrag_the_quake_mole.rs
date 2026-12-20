//! Anzrag, the Quake-Mole — {2}{R}{G} — Legendary Creature — Mole God
//! Oracle: Whenever Anzrag becomes blocked, untap each creature you control. After this phase, there is an additional combat phase.
//! Oracle: {3}{R}{R}{G}{G}: Anzrag must be blocked each combat this turn if able.
//! Set: MKM #186 — Murders at Karlov Manor | Scryfall ID: 70e9d8b8-4b32-4414-b32f-1f47523239c5 | Oracle ID: 4adcd967-9ff7-4940-b8b9-0c4215bbcb75
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ANZRAG_THE_QUAKE_MOLE,
    oracle_id = "4adcd967-9ff7-4940-b8b9-0c4215bbcb75",
    scryfall_id = "70e9d8b8-4b32-4414-b32f-1f47523239c5",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Anzrag, the Quake-Mole",
        mana_cost = mana!("{2}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::MOLE, subtypes::creature::GOD],
        power = Some(8),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::BecomesBlocked,
            &[
                Effect::UntapAll {
                    filter: &Filter::YOUR_CREATURE
                },
                Effect::AdditionalCombatPhase {
                    followed_by_main_phase: false
                }
            ]
        ),
        activated!(
            cost!("{3}{R}{R}{G}{G}"),
            &[Effect::CreateContinuousEffect {
                layer: Layer::Text,
                filter: &Filter::This,
                modifier: Modifier::MustBeBlockedByAtLeastIfAble(1),
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
