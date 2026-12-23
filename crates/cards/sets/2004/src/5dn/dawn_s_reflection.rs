//! Dawn's Reflection — {3}{G} — Enchantment — Aura
//! Oracle: Enchant land
//! Oracle: Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any combination of colors.
//! Set: C18 #139 — Commander 2018 | Scryfall ID: 1366d406-4539-408f-93c1-f940327c1ba2 | Oracle ID: 362b7838-3b70-4a00-8c26-1c8b8a3b6acf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DAWN_S_REFLECTION,
    oracle_id = "362b7838-3b70-4a00-8c26-1c8b8a3b6acf",
    scryfall_id = "1366d406-4539-408f-93c1-f940327c1ba2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dawn's Reflection",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::LAND)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
        ),
        triggered!(
            Trigger::TappedForMana {
                by: PlayerRel::EachPlayer,
                filter: &Filter::AttachedToBySource
            },
            &[Effect::AddManaChoiceFor {
                who: PlayerRel::ControllerOfEvent,
                source: ManaSource::Choice(&[
                    ManaColor::White,
                    ManaColor::Blue,
                    ManaColor::Black,
                    ManaColor::Red,
                    ManaColor::Green
                ]),
                amount: Amount::Fixed(2),
                distribution: ManaDistribution::AnyCombination,
                restriction: None
            }]
        ),
    ],
);
