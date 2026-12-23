//! Dragon Man, Reformed Robot — {2}{W}{U} — Legendary Artifact Creature — Dragon Robot
//! Oracle: Flying
//! Oracle: Dragon Man's power is equal to the greatest mana value among noncreature permanents you control and noncreature cards in your graveyard.
//! Oracle: You may cast this card from your graveyard by discarding a card in addition to paying its other costs.
//! Set: MSC #82 — Marvel Super Heroes Commander | Scryfall ID: 527e930b-b233-432c-a0dc-73c68ea3f686 | Oracle ID: c03ca2e6-fcce-4018-952f-1c451ab92cfd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

// "Noncreature permanents you control and noncreature cards in your graveyard".
static HIS_PARTS: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::LacksType(TypeSet::CREATURE),
        Filter::ControlledByYou,
        Filter::InZone(ZoneRef::Battlefield),
    ]),
    Filter::And(&[
        Filter::LacksType(TypeSet::CREATURE),
        Filter::OwnedByYou,
        Filter::InZone(ZoneRef::Graveyard),
    ]),
]);

card!(
    index = index::DRAGON_MAN_REFORMED_ROBOT,
    oracle_id = "c03ca2e6-fcce-4018-952f-1c451ab92cfd",
    scryfall_id = "527e930b-b233-432c-a0dc-73c68ea3f686",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dragon Man, Reformed Robot",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DRAGON, subtypes::creature::ROBOT],
        power = Some(0),
        toughness = Some(5)
    )],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPTSeparate {
                power: PtCount::GreatestManaValueAmong(&HIS_PARTS),
                toughness: PtCount::Fixed(5)
            }
        ),
        static_ability!(
            Filter::This,
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::Zones(&[ZoneRef::Graveyard]),
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::NormalPlus(cost!(Discard(&Filter::Any)))
            },
            zone = ZoneRef::Graveyard
        )
    ],
);
