//! All-Out Assault — {2}{R}{W}{B} — Enchantment
//! Oracle: Creatures you control get +1/+1 and have deathtouch.
//! Oracle: When this enchantment enters, if it's your main phase, there is an additional combat phase after this phase followed by an additional main phase. When you next attack this turn, untap each creature you control.
//! Set: TDM #167 — Tarkir: Dragonstorm | Scryfall ID: b74876d8-f6a6-4b47-b960-b01a331bab01 | Oracle ID: de8c0e2d-3207-4bc6-83ef-91e33b26a981
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static MAIN_PHASE_OF_YOURS: Condition = Condition::All(&[
    Condition::Not(&Condition::Any(&[
        Condition::DuringCombat,
        Condition::DuringStep(StepKind::Upkeep),
        Condition::DuringStep(StepKind::Draw),
        Condition::DuringStep(StepKind::End),
    ])),
    Condition::YourTurn,
]);

card!(
    index = index::ALL_OUT_ASSAULT,
    oracle_id = "de8c0e2d-3207-4bc6-83ef-91e33b26a981",
    scryfall_id = "b74876d8-f6a6-4b47-b960-b01a331bab01",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "All-Out Assault",
        mana_cost = mana!("{2}{R}{W}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(1, 1)),
        static_ability!(
            Filter::YOUR_CREATURE,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH)
        ),
        triggered!(
            Trigger::ETB,
            &[
                Effect::AdditionalCombatPhase {
                    followed_by_main_phase: true
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::OnTrigger {
                        trigger: &Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
                        watch: TriggerRemember::None,
                        duration: DelayedDuration::OneShotThisTurn
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::None,
                    effects: &[Effect::UntapAll {
                        filter: &Filter::YOUR_CREATURE
                    }]
                }
            ],
            condition = Some(MAIN_PHASE_OF_YOURS)
        ),
    ],
);
