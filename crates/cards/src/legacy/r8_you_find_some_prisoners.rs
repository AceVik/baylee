//! You Find Some Prisoners before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::YOU_FIND_SOME_PRISONERS,
    oracle_id = "467c526a-02a7-405d-98de-c632ea83519b",
    scryfall_id = "0f2a95ae-feb2-42c3-99b4-9ea7a491d326",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "You Find Some Prisoners",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
            ),
            mode!(
                &[Effect::RevealUntilThen {
                    library: PlayerRel::Chosen,
                    filter: &Filter::Any,
                    count: Amount::Fixed(3),
                    max_revealed: Some(Amount::Fixed(3)),
                    exile_while_revealing: true,
                    found: RevealUntilFound::Exile,
                    rest: RevealUntilRest::Exile,
                    then: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::Chosen,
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
                                .spend_mana_as_any_color()
                        }],
                        for_unchosen: &[]
                    }]
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
            )
        ]
    },],
);
