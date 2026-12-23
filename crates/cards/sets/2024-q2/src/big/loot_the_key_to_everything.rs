//! Loot, the Key to Everything — {G}{U}{R} — Legendary Creature — Beast Noble
//! Oracle: Ward {1}
//! Oracle: At the beginning of your upkeep, exile the top X cards of your library, where X is the number of card types among other nonland permanents you control. You may play those cards this turn.
//! Set: BIG #21 — The Big Score | Scryfall ID: fb169fa2-c92e-45f7-89a2-0ca0e3910a1c | Oracle ID: 542be13f-b9c0-4b79-b486-be576c531a82
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_NONLAND: Filter =
    Filter::And(&[Filter::Another, Filter::NONLAND, Filter::ControlledByYou]);

card!(
    index = index::LOOT_THE_KEY_TO_EVERYTHING,
    oracle_id = "542be13f-b9c0-4b79-b486-be576c531a82",
    scryfall_id = "fb169fa2-c92e-45f7-89a2-0ca0e3910a1c",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Loot, the Key to Everything",
        mana_cost = mana!("{G}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::BEAST, subtypes::creature::NOBLE],
        power = Some(1),
        toughness = Some(2)
    )],
    abilities = &[
        AbilityDef::Ward { mana: 1 },
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::ExileTopWithPermission {
                who: PlayerRel::You,
                count: Amount::DistinctCardTypesInZone {
                    zone: ZoneSel::Battlefield,
                    filter: &OTHER_NONLAND
                },
                permission: ExilePermission::play(PlayWindow::ThisTurn)
            }]
        )
    ],
);
