//! Qasali Ambusher — {1}{G}{W} — Creature — Cat Warrior
//! Oracle: Reach
//! Oracle: If a creature is attacking you and you control a Forest and a Plains, you may cast this creature without paying its mana cost and as though it had flash.
//! Set: ALA #184 — Shards of Alara | Scryfall ID: be4e1284-eea2-4fc4-99e4-ed53176939ba | Oracle ID: cbd106fb-c9c5-4c5e-8801-619b7c8ff5a6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ATTACKING_YOU: Filter = Filter::And(&[Filter::CREATURE, Filter::AttackingYou]);
static YOUR_FOREST: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::FOREST),
    Filter::ControlledByYou,
]);
static YOUR_PLAINS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::PLAINS),
    Filter::ControlledByYou,
]);

card!(
    index = index::QASALI_AMBUSHER,
    oracle_id = "cbd106fb-c9c5-4c5e-8801-619b7c8ff5a6",
    scryfall_id = "be4e1284-eea2-4fc4-99e4-ed53176939ba",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::REACH,
    faces = &[face!(
        name = "Qasali Ambusher",
        mana_cost = mana!("{1}{G}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::WARRIOR],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::MayCastWithAltCost {
            who: PlayerRel::You,
            zones: AltCastZones::Zones(&[ZoneRef::Hand]),
            grant_zone_permission: false,
            allow_lands: false,
            with_flash: true,
            max_mana_value: None,
            once_per_turn: false,
            price: AltCastPrice::Mana(ManaCost::ZERO)
        },
        condition = Some(Condition::All(&[
            Condition::BattlefieldCount(&ATTACKING_YOU, 1),
            Condition::ControlCount(&YOUR_FOREST, 1),
            Condition::ControlCount(&YOUR_PLAINS, 1)
        ])),
        zone = ZoneRef::Hand
    ),],
);
