//! Divine Reckoning as rules revision 6 holds it: one player gives up what they
//! do not keep before the next is asked. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static CHOOSE1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByChooser]);

card!(
    index = index::DIVINE_RECKONING,
    oracle_id = "15d8b339-7520-43c9-b2dc-4a936357042b",
    scryfall_id = "cbb97027-d6bc-4529-960d-6b0ab2af9c50",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Divine Reckoning",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{5}{W}{W}")),
    ),],
    abilities = &[spell!(&[Effect::RepeatEach {
        domain: RepeatDomain::EachPlayer,
        effects: &[Effect::ChooseCardEx {
            chooser: PlayerRel::EventPlayer,
            zone: ChooseZone::Battlefield,
            filter: &CHOOSE1,
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::None,
            then: &[],
            for_unchosen: &[Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::Destroy {
                    target: TargetSpec::EventObject,
                    no_regen: false
                }]
            }]
        }]
    }]),],
);
