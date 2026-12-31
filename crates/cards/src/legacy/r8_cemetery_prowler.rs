//! Cemetery Prowler before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CEMETERY_PROWLER,
    oracle_id = "fa53cc50-f06f-44b0-850f-cfa6e0caa4c5",
    scryfall_id = "b124ccc4-76e3-41a4-92b2-8f1d06ea9cb8",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cemetery Prowler",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WOLF],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::You),
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Exile,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::You),
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Exile,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        ),
        static_ability!(
            Filter::Any,
            Modifier::SpellsCostLessPerSharedCardTypeWithExiled {
                who: PlayerRel::You
            }
        ),
    ],
);
