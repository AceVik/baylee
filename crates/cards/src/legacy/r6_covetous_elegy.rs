//! Covetous Elegy as rules revision 6 holds it: the Treasures it makes enter
//! untapped. Fixed in revision 7 (`COMPAT(rules_revision 7)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays
//! with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static CHOOSE1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByChooser]);

card!(
    index = index::COVETOUS_ELEGY,
    oracle_id = "dd69ef80-d30c-4b15-aec8-4154dc20cb25",
    scryfall_id = "f8f1f5e8-c1bf-405f-b8e3-655d5558e18d",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Covetous Elegy",
        mana_cost = mana!("{4}{W}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::RepeatEach {
            domain: RepeatDomain::EachPlayer,
            effects: &[Effect::ChooseCardEx {
                chooser: PlayerRel::EventPlayer,
                zone: ChooseZone::Battlefield,
                filter: &CHOOSE1,
                min: 0,
                max: Amount::Fixed(2),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[Effect::RepeatEachObject {
                    zone: ZoneSel::Battlefield,
                    filter: &Filter::Any,
                    only_found: true,
                    then: &[Effect::SacrificeEvent]
                }]
            }]
        },
        Effect::CreateTokenN {
            token: &generated_tokens::TREASURE,
            amount: Amount::CountOf {
                filter: &Filter::OPPONENT_CREATURE,
                zone: ZoneSel::Battlefield
            }
        }
    ]),],
);
