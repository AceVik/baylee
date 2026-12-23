//! Najeela, the Blade-Blossom — {2}{R} — Legendary Creature — Human Warrior
//! Oracle: Whenever a Warrior attacks, you may have its controller create a 1/1 white Warrior creature token that's tapped and attacking.
//! Oracle: {W}{U}{B}{R}{G}: Untap all attacking creatures. They gain trample, lifelink, and haste until end of turn. After this phase, there is an additional combat phase. Activate only during combat.
//! Set: BBD #62 — Battlebond | Scryfall ID: 2cb1d1da-6077-46b5-8c63-39882b8016f2 | Oracle ID: 09619943-6aec-4080-ace5-a0c6ebb23f1c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WARRIOR: Filter = Filter::HasSubtype(subtypes::creature::WARRIOR);

card!(
    index = index::NAJEELA_THE_BLADE_BLOSSOM,
    oracle_id = "09619943-6aec-4080-ace5-a0c6ebb23f1c",
    scryfall_id = "2cb1d1da-6077-46b5-8c63-39882b8016f2",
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
        name = "Najeela, the Blade-Blossom",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&WARRIOR),
            &[Effect::MayDo {
                effects: &[Effect::AsPlayer {
                    who: PlayerRel::ControllerOfEvent,
                    effects: &[Effect::CreateTokenAttacking {
                        token: &generated_tokens::WARRIOR_1_1_WHITE,
                        amount: Amount::Fixed(1),
                        sacrifice_at_next_end_step: false
                    }]
                }]
            }]
        ),
        activated!(
            cost!("{W}{U}{B}{R}{G}"),
            &[
                Effect::UntapAll {
                    filter: &Filter::ATTACKING_CREATURE
                },
                Effect::PumpFilter {
                    filter: &Filter::ATTACKING_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::TRAMPLE
                        .union(KeywordSet::LIFELINK)
                        .union(KeywordSet::HASTE),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AdditionalCombatPhase {
                    followed_by_main_phase: false
                }
            ],
            condition = Some(Condition::DuringCombat)
        ),
    ],
);
