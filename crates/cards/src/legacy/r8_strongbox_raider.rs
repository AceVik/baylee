//! Strongbox Raider before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STRONGBOX_RAIDER,
    oracle_id = "ba5a2689-3578-4b1a-99d6-6b6d2356330e",
    scryfall_id = "b2223eb8-59f9-489b-a3f3-b6496218cb79",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Strongbox Raider",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ORC, subtypes::creature::PIRATE],
        power = Some(5),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::Any,
                count: Amount::Fixed(2),
                max_revealed: Some(Amount::Fixed(2)),
                exile_while_revealing: true,
                found: RevealUntilFound::Exile,
                rest: RevealUntilRest::Exile,
                then: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Found,
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::ExileWithPermission {
                        target: TargetSpec::EventObject,
                        until: None,
                        permission: ExilePermission::play(PlayWindow::ThroughYourNextTurn)
                    }],
                    for_unchosen: &[]
                }]
            }]
        }],
        condition = Some(Condition::AttackedWithAtLeast(1))
    ),],
);
