//! Ark of Hunger — {2}{R}{W} — Artifact
//! Oracle: Whenever one or more cards leave your graveyard, this artifact deals 1 damage to each opponent and you gain 1 life.
//! Oracle: {T}: Mill a card. You may play that card this turn.
//! Set: SOS #173 — Secrets of Strixhaven | Scryfall ID: 79d01c19-162b-4a12-9e27-18366d95eaa0 | Oracle ID: 2c654772-c786-4966-a46e-9556bbf31d7c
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
    index = index::ARK_OF_HUNGER,
    oracle_id = "2c654772-c786-4966-a46e-9556bbf31d7c",
    scryfall_id = "79d01c19-162b-4a12-9e27-18366d95eaa0",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ark of Hunger",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ChangesZoneAll {
                origin: Some(ZoneRef::Graveyard),
                destination: None,
                filter: &Filter::OwnedByYou,
                exclude_self: false
            },
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(1),
                    target: TargetSpec::Player(PlayerRel::EachOpponent)
                },
                Effect::gain_life(1)
            ]
        ),
        activated!(Cost::TAP, &[MILL_AND_PLAY]),
    ],
);
