//! Storm of Forms — {3}{U} — Instant
//! Oracle: When you cast this spell, copy it for each kind of counter among permanents you control. You may choose new targets for the copies.
//! Oracle: Return target nonland permanent to its owner's hand.
//! Set: NCC #32 — New Capenna Commander | Scryfall ID: 5fab4f0d-006d-4a94-80ba-924f19b42f63 | Oracle ID: e9a08492-3d2c-4c7a-8198-ef4193f5758a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::STORM_OF_FORMS,
    oracle_id = "e9a08492-3d2c-4c7a-8198-ef4193f5758a",
    scryfall_id = "5fab4f0d-006d-4a94-80ba-924f19b42f63",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Storm of Forms",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[
        spell!(
            &[Effect::ReturnToHand {
                target: TargetSpec::Object(&Filter::NONLAND)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONLAND)))
        ),
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::CopySpellOrAbility {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::CounterKindsAmong(&Filter::ControlledByYou),
                mods: &[],
                may_choose_new_targets: true
            }]
        ),
    ],
);
