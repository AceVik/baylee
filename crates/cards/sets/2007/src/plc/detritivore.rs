//! Detritivore — {2}{R}{R} — Creature — Lhurgoyf
//! Oracle: Detritivore's power and toughness are each equal to the number of nonbasic land cards in your opponents' graveyards.
//! Oracle: Suspend X—{X}{3}{R}. X can't be 0. (Rather than cast this card from your hand, you may pay {X}{3}{R} and exile it with X time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
//! Oracle: Whenever a time counter is removed from this card while it's exiled, destroy target nonbasic land.
//! Set: PLC #96 — Planar Chaos | Scryfall ID: 2ec01f4b-b3df-4e2b-ae93-2f2d0cc279bd | Oracle ID: ba5fa5ca-f72d-49dd-9f86-e6e1292f5bf0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONBASIC_LAND: Filter = Filter::And(&[
    Filter::LAND,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::BASIC)),
]);

card!(
    index = index::DETRITIVORE,
    oracle_id = "ba5fa5ca-f72d-49dd-9f86-e6e1292f5bf0",
    scryfall_id = "2ec01f4b-b3df-4e2b-ae93-2f2d0cc279bd",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Detritivore",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LHURGOYF],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::InGraveyards {
                    who: PlayerRel::EachOpponent,
                    filter: &NONBASIC_LAND
                },
                toughness_plus: 0
            }
        ),
        activated!(
            cost!("{X}{3}{R}", ExileSelf),
            &[Effect::SuspendWithX],
            x_value = ActivationX::AtLeast(1),
            zone = ActivationZone::Hand
        ),
        triggered!(
            Trigger::TimeCounterRemoved(None),
            &[Effect::destroy(TargetSpec::Object(&NONBASIC_LAND))],
            targets = Some(TargetReq::one(TargetSpec::Object(&NONBASIC_LAND))),
            zone = TriggerZone::Exile
        ),
    ],
);
