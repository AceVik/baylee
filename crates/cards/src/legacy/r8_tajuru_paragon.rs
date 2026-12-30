//! Tajuru Paragon before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::This, Filter::Kicked]);

static DIG2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::SharesCreatureTypeWith(&Filter::This),
]);

card!(
    index = index::TAJURU_PARAGON,
    oracle_id = "b03a9d03-4853-4856-8cfa-ad4085e0e3e3",
    scryfall_id = "a045dd0f-953a-4022-8f29-0758f2b6ccaa",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tajuru Paragon",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF],
        power = Some(3),
        toughness = Some(2),
        additional_costs = &[cost!("{3}")],
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::CLERIC)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::CLERIC),
            zone = ZoneRef::NotBattlefield
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::ROGUE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::ROGUE),
            zone = ZoneRef::NotBattlefield
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::WARRIOR)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::WARRIOR),
            zone = ZoneRef::NotBattlefield
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::WIZARD)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddSubtype(subtypes::creature::WIZARD),
            zone = ZoneRef::NotBattlefield
        ),
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(6),
                reveal_all: true,
                reveal_chosen: false,
                filter: &DIG2,
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Hand,
                rest: PeekRestDest::BottomOfLibrary { random: true },
                if_picked: &[]
            }]
        ),
    ],
);
