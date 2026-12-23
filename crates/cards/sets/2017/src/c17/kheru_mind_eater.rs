//! Kheru Mind-Eater — {2}{B} — Creature — Vampire
//! Oracle: Menace
//! Oracle: Whenever this creature deals combat damage to a player, that player exiles a card from their hand face down.
//! Oracle: You may look at cards exiled with this creature, and you may play lands and cast spells from among those cards.
//! Set: C17 #17 — Commander 2017 | Scryfall ID: e6246cf3-76bd-476b-9cd9-789b6ad48887 | Oracle ID: dfea918b-5702-4c12-ba36-e6aa4ace09c7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KHERU_MIND_EATER,
    oracle_id = "dfea918b-5702-4c12-ba36-e6aa4ace09c7",
    scryfall_id = "e6246cf3-76bd-476b-9cd9-789b6ad48887",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::MENACE,
    faces = &[face!(
        name = "Kheru Mind-Eater",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::EventPlayer,
                    zone: ChooseZone::Hand(PlayerRel::EventPlayer),
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::ExileFaceDown {
                    cards: HiddenCards::Defined(DefinedObjects::Remembered),
                    seen_by: HiddenSight::ControllerOfThis
                }]
            }]
        ),
        static_ability!(
            Filter::Any,
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::LinkedExile,
                grant_zone_permission: true,
                allow_lands: true,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal
            }
        ),
    ],
);
