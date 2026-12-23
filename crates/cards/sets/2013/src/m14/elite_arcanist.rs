//! Elite Arcanist — {3}{U} — Creature — Human Wizard
//! Oracle: When this creature enters, you may exile an instant card from your hand.
//! Oracle: {X}, {T}: Copy the exiled card. You may cast the copy without paying its mana cost. X is the mana value of the exiled card.
//! Set: M14 #54 — Magic 2014 | Scryfall ID: 99b225fe-c07d-4d8a-bf2b-c1777bd29061 | Oracle ID: 5bc3c4e2-087d-4255-a576-0b17ed1e8c3f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ELITE_ARCANIST,
    oracle_id = "5bc3c4e2-087d-4255-a576-0b17ed1e8c3f",
    scryfall_id = "99b225fe-c07d-4d8a-bf2b-c1777bd29061",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Elite Arcanist",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileChosenFromHandWithSource(&Filter::INSTANT)]
            }]
        ),
        activated!(
            cost!("{X}", TapSelf),
            &[Effect::MayCopyCastLinkedExile],
            x_value = ActivationX::Defined(Amount::TotalManaValueInZone {
                zone: ZoneSel::LinkedExile,
                filter: &Filter::Any
            })
        ),
    ],
);
