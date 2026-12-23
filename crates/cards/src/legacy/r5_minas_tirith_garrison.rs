//! Minas Tirith Garrison as rules revision 5 holds it: of the permanents chosen
//! to be tapped only the first is. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
    Filter::Untapped,
]);

card!(
    index = index::MINAS_TIRITH_GARRISON,
    oracle_id = "b1cc49cd-5039-4c31-a895-4ebf869fc5e4",
    scryfall_id = "bf30fc6c-9121-4d2d-be69-9d5e84250e4a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Minas Tirith Garrison",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(0),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPTSeparate {
                power: PtCount::CardsInHand(PlayerRel::You),
                toughness: PtCount::Fixed(5)
            }
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &TAP_CHOICE1,
                    min: 0,
                    max: Amount::Fixed(255),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::TapEventObject],
                    for_unchosen: &[]
                }],
                then: &[Effect::DrawCards {
                    amount: Amount::RememberedCount
                }]
            }]
        ),
    ],
);
