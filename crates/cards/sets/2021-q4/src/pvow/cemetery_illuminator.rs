//! Cemetery Illuminator — {1}{U}{U} — Creature — Spirit
//! Oracle: Flying
//! Oracle: Whenever this creature enters or attacks, exile a card from a graveyard.
//! Oracle: You may look at the top card of your library any time.
//! Oracle: Once each turn, you may cast a spell from the top of your library if it shares a card type with a card exiled with this creature.
//! Set: VOW #50 — Innistrad: Crimson Vow | Scryfall ID: 5f619464-dc3b-4265-b4e4-2578034bf5bf | Oracle ID: 14fe4531-96cd-415b-aa4a-b41fd271d902
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const EXILE_ONE: &[Effect] = &[Effect::ChooseCardEx {
    chooser: PlayerRel::You,
    zone: ChooseZone::Graveyard(PlayerRel::EachPlayer),
    filter: &Filter::Any,
    min: 1,
    max: Amount::Fixed(1),
    reveal_chosen: false,
    movement: ChooseMove::ExileLinked,
    not_chosen_movement: ChooseMove::None,
    then: &[],
    for_unchosen: &[],
}];

card!(
    index = index::CEMETERY_ILLUMINATOR,
    oracle_id = "14fe4531-96cd-415b-aa4a-b41fd271d902",
    scryfall_id = "5f619464-dc3b-4265-b4e4-2578034bf5bf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Cemetery Illuminator",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, EXILE_ONE),
        triggered!(Trigger::Attacks(&Filter::This), EXILE_ONE),
        static_ability!(Filter::Any, Modifier::LookAtLibraryTop),
        static_ability!(
            Filter::And(&[
                Filter::NONLAND,
                Filter::Shares(Shared::CardType, SharedWith::ExiledWithSource),
            ]),
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::TopOfLibrary,
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: true,
                price: AltCastPrice::Normal
            }
        ),
    ],
);
