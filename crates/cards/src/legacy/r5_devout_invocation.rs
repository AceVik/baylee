//! Devout Invocation as rules revision 5 holds it: of the permanents chosen to
//! be tapped only the first is. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::DEVOUT_INVOCATION,
    oracle_id = "fab491b0-b820-4027-996f-390c97df1e96",
    scryfall_id = "8a286954-fb40-4440-9f0e-a28367c6823c",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Devout Invocation",
        mana_cost = mana!("{6}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::CaptureAffected {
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
        then: &[Effect::CreateTokenN {
            token: &generated_tokens::ANGEL_4_4_WHITE_FLYING,
            amount: Amount::RememberedCount
        }]
    }]),],
);
