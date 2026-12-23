//! Helm of Obedience — {4} — Artifact
//! Oracle: {X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X cards have been put into their graveyard this way, whichever comes first. If one or more creature cards were put into that graveyard this way, sacrifice this artifact and put one of them onto the battlefield under your control. X can't be 0.
//! Set: ME2 #210 — Masters Edition II | Scryfall ID: ec837c3e-a66f-43c0-adb4-4eefe7888cac | Oracle ID: 16cadebf-c484-41f8-9e38-5c2c528f5b54
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// The process goes on while no creature card and fewer than X cards have
/// reached the graveyard, and there is a card left to mill.
static NOT_YET: Condition = Condition::All(&[
    Condition::Not(&Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::Milled(&Filter::CREATURE)),
        1,
    )),
    Condition::AmountCompare {
        left: &Amount::ThisWay(ThisWay::Milled(&Filter::Any)),
        op: AmountCmp::LessThan,
        right: &Amount::X,
    },
    Condition::AmountAtLeast(Amount::LibrarySize(PlayerRel::Chosen), 1),
]);
static CREATURE_IN_THE_GRAVEYARD: Filter =
    Filter::And(&[Filter::CREATURE, Filter::InZone(ZoneRef::Graveyard)]);

card!(
    index = index::HELM_OF_OBEDIENCE,
    oracle_id = "16cadebf-c484-41f8-9e38-5c2c528f5b54",
    scryfall_id = "ec837c3e-a66f-43c0-adb4-4eefe7888cac",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Helm of Obedience",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{X}", TapSelf),
        &[Effect::CaptureAffected {
            first: &[Effect::RepeatProcess {
                effects: &[Effect::Mill {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::Chosen
                }],
                max_times: None,
                pre_condition: None,
                post_condition: Some(NOT_YET),
                optional: false,
                optional_before_first: false,
                per_pass_this_way: false
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Milled(&Filter::CREATURE)),
                    1
                ),
                then: &[
                    Effect::SacrificeSelf,
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &CREATURE_IN_THE_GRAVEYARD,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::Battlefield { tapped: false },
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    }
                ],
                otherwise: &[]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
        x_value = ActivationX::AtLeast(1)
    ),],
);
