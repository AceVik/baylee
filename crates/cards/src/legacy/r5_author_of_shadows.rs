//! Author of Shadows as rules revision 5 holds it: the card could also be
//! played as a land. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AUTHOR_OF_SHADOWS,
    oracle_id = "8bad4e43-4375-4e7f-897e-d28be72308d7",
    scryfall_id = "95b5fc08-5c50-4ec9-9788-54f95c4ce916",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Author of Shadows",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHADE, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CaptureAffected {
            first: &[Effect::ExileGraveyard {
                player: PlayerRel::EachOpponent
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::NONLAND,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::ExileWithPermission {
                    target: TargetSpec::EventObject,
                    until: None,
                    permission: ExilePermission::play(PlayWindow::WhileExiled)
                        .spend_mana_as_any_color()
                }],
                for_unchosen: &[]
            }]
        }]
    ),],
);
