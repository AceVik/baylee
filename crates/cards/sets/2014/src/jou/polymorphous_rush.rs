//! Polymorphous Rush — {2}{U} — Instant
//! Oracle: Strive — This spell costs {1}{U} more to cast for each target beyond the first.
//! Oracle: Choose a creature on the battlefield. Any number of target creatures you control each become a copy of that creature until end of turn.
//! Set: JOU #46 — Journey into Nyx | Scryfall ID: 2ff5f703-339f-430c-b342-77bcc2c63222 | Oracle ID: 3098626a-b786-4f54-83df-51833729c1ec
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::POLYMORPHOUS_RUSH,
    oracle_id = "3098626a-b786-4f54-83df-51833729c1ec",
    scryfall_id = "2ff5f703-339f-430c-b342-77bcc2c63222",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Polymorphous Rush",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[
        AbilityDef::strive(mana!("{1}{U}")),
        spell!(
            // Chosen as this resolves, not targeted.
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &Filter::CREATURE,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::BecomeCopy {
                    subject: TargetSlot::First,
                    subject_filter: None,
                    original: TargetSpec::EventObject,
                    original_is_second_target: false,
                    until_eot: true,
                    mods: &[]
                }],
                for_unchosen: &[]
            }],
            targets = Some(TargetReq::up_to(
                TargetSpec::Object(&Filter::YOUR_CREATURE),
                255
            ))
        ),
    ],
);
