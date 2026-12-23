//! Mechanized Production — {2}{U}{U} — Enchantment — Aura
//! Oracle: Enchant artifact you control
//! Oracle: At the beginning of your upkeep, create a token that's a copy of enchanted artifact. Then if you control eight or more artifacts with the same name as one another, you win the game.
//! Set: MKC #109 — Murders at Karlov Manor Commander | Scryfall ID: eaf86997-68e8-4c37-99f1-db10ac08f54c | Oracle ID: 39d8406a-90c3-460c-b4e8-0f590573db51
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_ARTIFACT: Filter = Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]);

card!(
    index = index::MECHANIZED_PRODUCTION,
    oracle_id = "39d8406a-90c3-460c-b4e8-0f590573db51",
    scryfall_id = "eaf86997-68e8-4c37-99f1-db10ac08f54c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mechanized Production",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&YOUR_ARTIFACT)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&YOUR_ARTIFACT)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::CreateTokenCopy {
                    target: TargetSpec::Object(&Filter::AttachedToBySource),
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: false,
                    cleanup: CopyCleanup::None
                },
                Effect::IfCondition {
                    condition: Condition::ControlSameNamed(&Filter::ARTIFACT, 8),
                    then: &[Effect::WinGame],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
