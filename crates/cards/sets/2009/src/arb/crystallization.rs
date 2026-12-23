//! Crystallization — {G/U}{W} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature can't attack or block.
//! Oracle: When enchanted creature becomes the target of a spell or ability, exile that creature.
//! Set: ARB #144 — Alara Reborn | Scryfall ID: cd0e9e1b-bd37-43a7-abd3-4582315a268d | Oracle ID: 3e50d4c9-343b-42e7-b777-9d479e97e776
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CRYSTALLIZATION,
    oracle_id = "3e50d4c9-343b-42e7-b777-9d479e97e776",
    scryfall_id = "cd0e9e1b-bd37-43a7-abd3-4582315a268d",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Crystallization",
        mana_cost = mana!("{G/U}{W}"),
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
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::CantAttack
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::CantBlock(&Filter::Any)
        ),
        triggered!(
            Trigger::BecomesTargetEx {
                target: Some(&Filter::AttachedToBySource),
                you: false,
                any_player: false,
                source: TargetSourceKind::SpellOrAbility,
                source_controller: None,
                first_time_each_turn: false
            },
            &[Effect::exile(TargetSpec::EventObject)]
        ),
    ],
);
