//! Tablet of Discovery — {2}{R} — Artifact
//! Oracle: When this artifact enters, mill a card. You may play that card this turn. (To mill a card, put the top card of your library into your graveyard.)
//! Oracle: {T}: Add {R}.
//! Oracle: {T}: Add {R}{R}. Spend this mana only to cast instant and sorcery spells.
//! Set: SOS #132 — Secrets of Strixhaven | Scryfall ID: 13059664-a940-4a66-8100-0c90b884bab4 | Oracle ID: 19cf5798-4600-4a66-b1c7-de77bde157d0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Mill a card. You may play that card this turn.": the permission is for
/// that one card, wherever in public it went (CR 701.17c), until the turn ends.
const MILL_AND_PLAY: Effect = Effect::CaptureAffected {
    first: &[Effect::Mill {
        amount: Amount::Fixed(1),
        target: PlayerRel::You,
    }],
    then: &[Effect::ForEachRemembered {
        filter: &Filter::Any,
        effects: &[Effect::AddTempModifier {
            target: TargetSpec::EventObject,
            modifier: Modifier::ZonePlayGrant(ZonePlayGrant {
                who: PlayerRel::You,
                zones: AltCastZones::Zones(&[ZoneRef::Graveyard, ZoneRef::Exile]),
                grant_zone_permission: true,
                allow_lands: true,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal,
                mana_spending: ZonePlayManaSpending::Exact,
                rider: ZonePlayCastRider::None,
                your_turn_only: false,
                as_sorcery_only: false,
                mana_cost_must_contain: None,
            }),
            duration: Duration::UntilEndOfTurn,
        }],
    }],
};

card!(
    index = index::TABLET_OF_DISCOVERY,
    oracle_id = "19cf5798-4600-4a66-b1c7-de77bde157d0",
    scryfall_id = "13059664-a940-4a66-8100-0c90b884bab4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tablet of Discovery",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[MILL_AND_PLAY]),
        mana_ability!(&[Effect::mana(ManaColor::Red, 1)]),
        mana_ability!(&[Effect::mana(ManaColor::Red, 2)
            .restricted(&Filter::INSTANT_OR_SORCERY, SpendRider::None)]),
    ],
);
