//! Soul Tithe — {1}{W} — Enchantment — Aura
//! Oracle: Enchant nonland permanent
//! Oracle: At the beginning of the upkeep of enchanted permanent's controller, that player sacrifices it unless they pay {X}, where X is its mana value.
//! Set: RTR #23 — Return to Ravnica | Scryfall ID: 77e546ce-f498-4136-9015-bb262c301716 | Oracle ID: 60ff5af4-eb95-4544-9f63-d42c22112486
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOUL_TITHE,
    oracle_id = "60ff5af4-eb95-4544-9f63-d42c22112486",
    scryfall_id = "77e546ce-f498-4136-9015-bb262c301716",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Soul Tithe",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::NONLAND)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONLAND)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::ControllerOfAttached
            },
            &[Effect::PlayerMayPayOr {
                player: PlayerRel::ControllerOfAttached,
                mana: Amount::TotalManaValueInZone {
                    zone: ZoneSel::Battlefield,
                    filter: &Filter::AttachedToBySource
                },
                effect: &Effect::SacrificeAll {
                    filter: &Filter::AttachedToBySource
                }
            }]
        ),
    ],
);
