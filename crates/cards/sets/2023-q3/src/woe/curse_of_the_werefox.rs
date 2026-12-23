//! Curse of the Werefox — {2}{G} — Sorcery
//! Oracle: Create a Monster Role token attached to target creature you control. When you do, that creature fights up to one target creature you don't control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 and has trample. Creatures that fight each deal damage equal to their power to the other.)
//! Set: WOE #167 — Wilds of Eldraine | Scryfall ID: 89148458-1fd6-48ef-a2d9-7b434c9723ec | Oracle ID: 64b41b54-ca22-41df-8bd3-dc4f7832fbb7
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static NOT_YOURS: Filter = f!(not_yours CREATURE);

card!(
    index = index::CURSE_OF_THE_WEREFOX,
    oracle_id = "64b41b54-ca22-41df-8bd3-dc4f7832fbb7",
    scryfall_id = "89148458-1fd6-48ef-a2d9-7b434c9723ec",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of the Werefox",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::CreateTokenAttached {
                token: &generated_tokens::MONSTER_ENCHANT_CREATURE_AD419DDA4,
                amount: Amount::Fixed(1),
                host: AttachHost::Spec(TargetSpec::Object(&Filter::YOUR_CREATURE))
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::RememberedCount, 1),
                then: &[Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Always,
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::up_to_one(TargetSpec::Object(&NOT_YOURS))),
                    remember: TriggerRemember::FirstTarget,
                    effects: &[Effect::Fight {
                        fighter: TargetSlot::EventObject,
                        foe: TargetSlot::First
                    }]
                }],
                otherwise: &[]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
