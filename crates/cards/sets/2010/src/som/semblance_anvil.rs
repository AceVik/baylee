//! Semblance Anvil — {3} — Artifact
//! Oracle: Imprint — When this artifact enters, you may exile a nonland card from your hand.
//! Oracle: Spells you cast that share a card type with the exiled card cost {2} less to cast.
//! Set: SOM #201 — Scars of Mirrodin | Scryfall ID: 0380b46d-1660-404d-9d11-705d8809ea46 | Oracle ID: bbd0c406-c995-46e0-898d-375fdbede203
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SEMBLANCE_ANVIL,
    oracle_id = "bbd0c406-c995-46e0-898d-375fdbede203",
    scryfall_id = "0380b46d-1660-404d-9d11-705d8809ea46",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Semblance Anvil",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::NONLAND,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::ExileLinked,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }]
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::ControlledByYou,
                Filter::Shares(Shared::CardType, SharedWith::ExiledWithSource),
            ]),
            Modifier::SpellsCostLess(2)
        ),
    ],
);
