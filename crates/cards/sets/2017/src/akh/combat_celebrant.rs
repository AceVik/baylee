//! Combat Celebrant — {2}{R} — Creature — Human Warrior
//! Oracle: If this creature hasn't been exerted this turn, you may exert it as it attacks. When you do, untap all other creatures you control and after this phase, there is an additional combat phase. (An exerted creature won't untap during your next untap step.)
//! Set: J25 #531 — Foundations Jumpstart | Scryfall ID: b943300e-e6af-4e7f-b936-62ef9c314916 | Oracle ID: 5e15ff93-99a0-4000-918e-4bd2c257188d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EXERTED: Filter = Filter::Did(Deed::Exerted, Since::ThisTurn);
static YOUR_OTHERS: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Another]);

card!(
    index = index::COMBAT_CELEBRANT,
    oracle_id = "5e15ff93-99a0-4000-918e-4bd2c257188d",
    scryfall_id = "b943300e-e6af-4e7f-b936-62ef9c314916",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Combat Celebrant",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::IfCondition {
            condition: Condition::ObjectMatches {
                what: &TargetSpec::ThisObject,
                filter: &EXERTED
            },
            then: &[],
            otherwise: &[
                Effect::MayDo {
                    effects: &[Effect::ExertSource]
                },
                Effect::Reflexive {
                    when: ReflexiveEvent::ExertedThis,
                    effects: &[
                        Effect::UntapAll {
                            filter: &YOUR_OTHERS
                        },
                        Effect::AdditionalCombatPhase {
                            followed_by_main_phase: false
                        }
                    ],
                    target: None
                }
            ]
        }]
    ),],
);
