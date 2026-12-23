//! Reality Acid — {2}{U} — Enchantment — Aura
//! Oracle: Enchant permanent
//! Oracle: Vanishing 3 (This Aura enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! Oracle: When this Aura leaves the battlefield, enchanted permanent's controller sacrifices it.
//! Set: TSR #81 — Time Spiral Remastered | Scryfall ID: a8510381-e05c-4cc4-98aa-c9327e18ec02 | Oracle ID: 232c297d-71b6-429f-99df-39a11dbcea40
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REALITY_ACID,
    oracle_id = "232c297d-71b6-429f-99df-39a11dbcea40",
    scryfall_id = "a8510381-e05c-4cc4-98aa-c9327e18ec02",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reality Acid",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::Time,
            amount: Amount::Fixed(3)
        }],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::Any)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::RemoveCounterSelf {
                kind: CounterKind::Time,
                n: 1
            }],
            condition = Some(Condition::CountersOnSelf(CounterKind::Time, 1))
        ),
        triggered!(
            Trigger::LastCounterRemoved {
                kind: CounterKind::Time,
                by: None
            },
            &[Effect::SacrificeSelf]
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::SacrificeAll {
                filter: &Filter::AttachedToBySource
            }]
        ),
    ],
);
