//! Limited Resources as rules revision 6 holds it: one player gives up what
//! they do not keep before the next is asked. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static CHOOSE1: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByChooser]);

card!(
    index = index::LIMITED_RESOURCES,
    oracle_id = "5b287dcc-f853-4df1-8ddf-5b8b2adc2873",
    scryfall_id = "20ae3609-a3cc-486c-94f6-b8f647adfb47",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Limited Resources",
        mana_cost = mana!("{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::RepeatEach {
                domain: RepeatDomain::EachPlayer,
                effects: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::EventPlayer,
                    zone: ChooseZone::Battlefield,
                    filter: &CHOOSE1,
                    min: 5,
                    max: Amount::Fixed(5),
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
            }]
        ),
        static_ability!(
            Filter::This,
            Modifier::PlayersCantPlay(&Filter::LAND),
            condition = Some(Condition::BattlefieldCount(&Filter::LAND, 10))
        ),
    ],
);
