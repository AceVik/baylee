//! Sunbird's Invocation as rules revision 9 holds it: a card cast from another
//! player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter = Filter::And(&[Filter::CastFromHand, Filter::ControlledByYou]);

static PLAY2: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::And(&[
        Filter::NONLAND,
        Filter::CmcAtMostAmount(&Amount::EventManaValue),
    ]),
    Filter::InZone(ZoneRef::Library),
]);

card!(
    index = index::SUNBIRD_S_INVOCATION,
    oracle_id = "10d482fd-e034-4187-b148-51fe15885360",
    scryfall_id = "75c1eb6a-2183-4f60-b075-f7289df35be7",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sunbird's Invocation",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::EventManaValue,
                reveal_all: true,
                reveal_chosen: false,
                filter: &Filter::Any,
                min_pick: 0,
                max_pick: 0,
                picked: PeekPickDest::StayOnTop,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &PLAY2,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::Play {
                        source: PlaySource::Subject(TargetSpec::EventObject),
                        filter: &Filter::Any,
                        controller: PlayerRel::You,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }],
                    for_unchosen: &[]
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::InZone(ZoneRef::Library),
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::BottomOfLibraryRandom,
                    then: &[],
                    for_unchosen: &[]
                }
            ]
        }]
    ),],
);
