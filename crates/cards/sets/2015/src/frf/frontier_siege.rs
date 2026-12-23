//! Frontier Siege — {3}{G} — Enchantment
//! Oracle: As this enchantment enters, choose Khans or Dragons.
//! Oracle: • Khans — At the beginning of each of your main phases, add {G}{G}.
//! Oracle: • Dragons — Whenever a creature you control with flying enters, you may have it fight target creature you don't control.
//! Set: TDC #256 — Tarkir: Dragonstorm Commander | Scryfall ID: f419710e-3a73-4db0-bf2e-e76730f22c4d | Oracle ID: 4cfaa5cf-cc3d-49a7-9544-38a8bb7e9ec1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static A_FLYER_OF_YOURS: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::HasKeyword(KeywordSet::FLYING),
]);
static NOT_YOURS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::FRONTIER_SIEGE,
    oracle_id = "4cfaa5cf-cc3d-49a7-9544-38a8bb7e9ec1",
    scryfall_id = "f419710e-3a73-4db0-bf2e-e76730f22c4d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Frontier Siege",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        // "Each of your main phases": the first, and every one after it (CR 505.1a).
        triggered!(
            Trigger::StepBegin {
                step: StepKind::FirstMain,
                whose: PlayerRel::You
            },
            &[Effect::mana(ManaColor::Green, 2)],
            condition = Some(Condition::ChosenMode(0))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::PostcombatMain,
                whose: PlayerRel::You
            },
            &[Effect::mana(ManaColor::Green, 2)],
            condition = Some(Condition::ChosenMode(0))
        ),
        triggered!(
            Trigger::EntersBattlefield(&A_FLYER_OF_YOURS),
            &[Effect::MayDo {
                effects: &[Effect::Fight {
                    fighter: TargetSlot::EventObject,
                    foe: TargetSlot::First
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS))),
            condition = Some(Condition::ChosenMode(1))
        ),
    ],
);
