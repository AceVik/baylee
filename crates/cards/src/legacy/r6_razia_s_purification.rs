//! Razia's Purification as rules revision 6 holds it: one player gives up what
//! they do not keep before the next is asked. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RAZIA_S_PURIFICATION,
    oracle_id = "60e95faf-1496-4298-9588-52b50b05fc6b",
    scryfall_id = "73bfefd3-bddd-47bb-92f3-9356a7bca637",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Razia's Purification",
        mana_cost = mana!("{4}{R}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::RepeatEach {
        domain: RepeatDomain::EachPlayer,
        effects: &[Effect::ChooseCardEx {
            chooser: PlayerRel::EventPlayer,
            zone: ChooseZone::Battlefield,
            filter: &Filter::ControlledByChooser,
            min: 3,
            max: Amount::Fixed(3),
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
    }]),],
);
