//! Cartographer's Hawk — {1}{W} — Creature — Bird
//! Oracle: Flying
//! Oracle: When this creature deals combat damage to a player who controls more lands than you, return it to its owner's hand. If you do, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
//! Set: CMM #18 — Commander Masters | Scryfall ID: 12d0b07f-9823-45b7-89bb-0a2a71833d46 | Oracle ID: ac8cf699-f67b-44da-bb79-eb95cfc0026d
// IMPLEMENTED — "To a player who controls more lands than you" describes the event and is
// asked once, when the damage is dealt (CR 603.2), so it is no intervening if.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PLAINS_CARD: Filter =
    Filter::And(&[Filter::LAND, Filter::HasSubtype(subtypes::land::PLAINS)]);

card!(
    index = index::CARTOGRAPHER_S_HAWK,
    oracle_id = "ac8cf699-f67b-44da-bb79-eb95cfc0026d",
    scryfall_id = "12d0b07f-9823-45b7-89bb-0a2a71833d46",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Cartographer's Hawk",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BIRD],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[
            Effect::ReturnToHand {
                target: TargetSpec::ThisObject
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::ReturnedToHand(&Filter::Any)),
                    1
                ),
                then: &[Effect::MayDo {
                    effects: &[Effect::SearchLibrary {
                        filter: &PLAINS_CARD,
                        finds: &[Find::BATTLEFIELD_TAPPED],
                        optional: true
                    }]
                }],
                otherwise: &[]
            }
        ],
        condition = Some(Condition::TriggerOnly(&Condition::PlayerIs(
            PlayerRel::DamagedPlayer,
            DefenderIs::Compared {
                what: PlayerMeasure::Controls(&Filter::LAND),
                op: AmountCmp::GreaterThan,
                with: ComparedWith::You,
            }
        )))
    ),],
);
