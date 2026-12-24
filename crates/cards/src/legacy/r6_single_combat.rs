//! Single Combat as rules revision 6 holds it: one player gives up what they do
//! not keep before the next is asked. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static CHOOSE1: Filter = Filter::And(&[
    Filter::CREATURE_OR_PLANESWALKER,
    Filter::ControlledByChooser,
]);

card!(
    index = index::SINGLE_COMBAT,
    oracle_id = "822ef47e-3f1b-40a6-8c5c-fea3d7deba5b",
    scryfall_id = "ce0e7c6a-e628-4327-a16f-2062c5a662df",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Single Combat",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::RepeatEach {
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
                    then: &[Effect::SacrificeEvent]
                }]
            }]
        },
        Effect::continuous(
            &Filter::Any,
            Modifier::PlayersCantCast {
                who: PlayerRel::EachPlayer,
                filter: &Filter::CREATURE_OR_PLANESWALKER
            },
            Duration::UntilEndOfYourNextTurn
        )
    ]),],
);
