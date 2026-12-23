//! Fall from Favor — {2}{U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: When this Aura enters, tap enchanted creature and you become the monarch.
//! Oracle: Enchanted creature doesn't untap during its controller's untap step unless that player is the monarch.
//! Set: CMM #93 — Commander Masters | Scryfall ID: 29679998-2fb4-4fb4-9048-27b6bf6b79e8 | Oracle ID: e89e1fae-bac3-4cc0-a233-24b9e08a5290
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FALL_FROM_FAVOR,
    oracle_id = "e89e1fae-bac3-4cc0-a233-24b9e08a5290",
    scryfall_id = "29679998-2fb4-4fb4-9048-27b6bf6b79e8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fall from Favor",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::ETB,
            &[
                Effect::TapAll {
                    filter: &Filter::AttachedToBySource
                },
                Effect::BecomeMonarch(PlayerRel::You),
            ]
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::DoesNotUntap,
            condition = Some(Condition::Not(&Condition::IsMonarch(
                PlayerRel::ControllerOfAttached
            )))
        ),
    ],
);
