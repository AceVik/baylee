//! Rona, Disciple of Gix — {1}{U}{B} — Legendary Creature — Human Artificer
//! Oracle: When Rona enters, you may exile target historic card from your graveyard. (Artifacts, legendaries, and Sagas are historic.)
//! Oracle: You may cast spells from among cards exiled with Rona.
//! Oracle: {4}, {T}: Exile the top card of your library.
//! Set: DOM #203 — Dominaria | Scryfall ID: 45420f5e-f7f8-4db7-9b54-e2fa1be22094 | Oracle ID: 409305b3-5373-4376-8096-c04a73184cef
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RONA_DISCIPLE_OF_GIX,
    oracle_id = "409305b3-5373-4376-8096-c04a73184cef",
    scryfall_id = "45420f5e-f7f8-4db7-9b54-e2fa1be22094",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rona, Disciple of Gix",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileLinked {
                    target: TargetSpec::CardInGraveyard(&Filter::Historic, PlayerRel::You),
                    until: None
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &Filter::Historic,
                PlayerRel::You
            )))
        ),
        static_ability!(
            Filter::Any,
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::LinkedExile,
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal
            }
        ),
        activated!(
            cost!("{4}", TapSelf),
            // One card, whatever it is, and linked: it is "exiled with Rona" too.
            &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::Any,
                count: Amount::Fixed(1),
                max_revealed: Some(Amount::Fixed(1)),
                exile_while_revealing: true,
                found: RevealUntilFound::ExileLinked,
                rest: RevealUntilRest::StayInLibrary,
                then: &[]
            }]
        ),
    ],
);
