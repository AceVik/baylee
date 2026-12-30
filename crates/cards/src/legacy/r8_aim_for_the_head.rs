//! Aim for the Head before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
]);

card!(
    index = index::AIM_FOR_THE_HEAD,
    oracle_id = "b191ae0c-7d54-459f-abe3-aab5d792e514",
    scryfall_id = "1174e8e1-2e8e-4070-9871-7d5d93e0dd56",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Aim for the Head",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[Effect::exile(TargetSpec::Object(&TARGET1))],
                targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
            ),
            mode!(
                &[Effect::ChooseCardEx {
                    chooser: PlayerRel::Chosen,
                    zone: ChooseZone::Hand(PlayerRel::Chosen),
                    filter: &Filter::Any,
                    min: 2,
                    max: Amount::Fixed(2),
                    reveal_chosen: false,
                    movement: ChooseMove::Exile,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
            )
        ]
    },],
);
