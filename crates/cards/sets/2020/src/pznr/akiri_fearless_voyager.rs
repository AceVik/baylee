//! Akiri, Fearless Voyager — {1}{R}{W} — Legendary Creature — Kor Warrior
//! Oracle: Whenever you attack a player with one or more equipped creatures, draw a card.
//! Oracle: {W}: You may unattach an Equipment from a creature you control. If you do, tap that creature and it gains indestructible until end of turn.
//! Set: CMM #335 — Commander Masters | Scryfall ID: fa135775-abcd-4a21-abb7-3aeb5a39df28 | Oracle ID: c03ae426-2536-4c20-a73a-a24e816f76b0
// IMPLEMENTED — one draw per player attacked with an equipped creature you
// control (CR 508.1); the Equipment to unattach is chosen on resolution, not
// targeted (CR 701.3d), and "that creature" is the one it was attached to.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "One or more equipped creatures" you attack with.
static EQUIPPED_ATTACKER: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Equipped]);

/// "An Equipment" on "a creature you control".
static EQUIPMENT_ON_YOUR_CREATURE: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::AttachedTo(&Filter::YOUR_CREATURE),
]);

/// The chosen Equipment and the creature it is attached to, remembered
/// together before it comes off.
static EQUIPMENT_AND_ITS_CREATURE: Filter = Filter::Or(&[
    Filter::IsRemembered,
    Filter::And(&[Filter::CREATURE, Filter::AttachedHostOfRemembered]),
]);

/// The chosen Equipment, among the two remembered.
static THE_EQUIPMENT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::IsRemembered,
]);

/// "That creature", among the two remembered.
static THAT_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::artifact::EQUIPMENT)),
    Filter::IsRemembered,
]);

card!(
    index = index::AKIRI_FEARLESS_VOYAGER,
    oracle_id = "c03ae426-2536-4c20-a73a-a24e816f76b0",
    scryfall_id = "fa135775-abcd-4a21-abb7-3aeb5a39df28",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Akiri, Fearless Voyager",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::KOR, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::AttackersDeclaredAtTarget {
                attackers: &EQUIPPED_ATTACKER,
                attacked: AttackedTargetKind::Player,
                exact_count: None
            },
            &[Effect::draw(1)]
        ),
        activated!(
            cost!("{W}"),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &EQUIPMENT_ON_YOUR_CREATURE,
                    min: 0,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::None,
                    then: &[]
                }],
                then: &[Effect::CaptureMatching {
                    filter: &EQUIPMENT_AND_ITS_CREATURE,
                    then: &[
                        Effect::Unattach {
                            target: TargetSpec::Object(&THE_EQUIPMENT)
                        },
                        Effect::TapAll {
                            filter: &THAT_CREATURE
                        },
                        Effect::PumpFilter {
                            filter: &THAT_CREATURE,
                            controlled_by: None,
                            power: Amount::Fixed(0),
                            toughness: Amount::Fixed(0),
                            keywords: KeywordSet::INDESTRUCTIBLE,
                            duration: Duration::UntilEndOfTurn
                        }
                    ]
                }]
            }]
        ),
    ],
);
