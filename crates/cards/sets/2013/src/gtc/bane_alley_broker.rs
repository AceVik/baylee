//! Bane Alley Broker — {1}{U}{B} — Creature — Human Rogue
//! Oracle: {T}: Draw a card, then exile a card from your hand face down.
//! Oracle: You may look at cards exiled with this creature.
//! Oracle: {U}{B}, {T}: Return a card exiled with this creature to its owner's hand.
//! Set: GTC #145 — Gatecrash | Scryfall ID: 7996df7f-70f5-412c-9573-9512e4e131ac | Oracle ID: 4993e373-4b76-4582-a789-6a3123e7ca89
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BANE_ALLEY_BROKER,
    oracle_id = "4993e373-4b76-4582-a789-6a3123e7ca89",
    scryfall_id = "7996df7f-70f5-412c-9573-9512e4e131ac",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bane Alley Broker",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
        power = Some(0),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!(TapSelf),
            &[
                Effect::draw(1),
                Effect::CaptureAffected {
                    first: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Hand(PlayerRel::You),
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
                }
            ]
        ),
        activated!(
            cost!("{U}{B}", TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Hand,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        ),
    ],
);
