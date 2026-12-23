//! Rivaz of the Claw as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPEND1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DRAGON),
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DRAGON),
    Filter::And(&[Filter::CastFromZone(ZoneRef::Graveyard), Filter::OwnedByYou]),
    Filter::ControlledByYou,
]);

static GRANTED_TRIGGER_3: AbilityDef =
    triggered!(Trigger::Dies(&Filter::This), &[Effect::ExileSource]);

card!(
    index = index::RIVAZ_OF_THE_CLAW,
    oracle_id = "ecff46b9-fcc9-4895-8b6f-c697fd15d01a",
    scryfall_id = "9a47573a-601e-4738-acef-16118289f939",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rivaz of the Claw",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::LIZARD, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        mana_ability!(
            &[Effect::mana_combination(ALL_MANA_COLORS, Amount::Fixed(2))
                .restricted(&SPEND1, SpendRider::None)]
        ),
        static_ability!(
            Filter::And(&[
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::DRAGON)
                ]),
                Filter::OwnedByYou
            ]),
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::Zones(&[ZoneRef::Graveyard]),
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: true,
                price: AltCastPrice::Normal
            },
            condition = Some(Condition::YourTurn)
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER2),
            &[Effect::ModifyEvent {
                modifier: Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_3),
                duration: Duration::Indefinitely
            }]
        ),
    ],
);
