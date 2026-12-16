//! Akiri, Fearless Voyager — {1}{R}{W} — Legendary Creature — Kor Warrior
//! Oracle: Whenever you attack a player with one or more equipped creatures, draw a card.
//! Oracle: {W}: You may unattach an Equipment from a creature you control. If you do, tap that creature and it gains indestructible until end of turn.
//! Set: CMM #335 — Commander Masters | Scryfall ID: fa135775-abcd-4a21-abb7-3aeb5a39df28 | Oracle ID: c03ae426-2536-4c20-a73a-a24e816f76b0
// IMPLEMENTED — one draw per player attacked with an equipped creature you
// control; the Equipment to unattach (CR 701.3d) is chosen on resolution, as
// the sentence names no target, and "that creature" is the one it was on.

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

/// "That creature": the one the chosen Equipment is on, read while it is
/// still on it. Read by what it carries and not by what it is, because the
/// creature can be an Equipment too (a Rabbit Battery standing as a
/// creature) and the Equipment can be a creature once it is off (the same
/// Battery, reconfigured, CR 702.151b).
static THAT_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedHostOfRemembered]);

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
                // The creature is tapped and shielded before the Equipment
                // comes off, while it can still be told by what it carries.
                // One resolution gives no priority and checks no state-based
                // action in between; the one difference is a trigger on the
                // host becoming tapped that asks whether it is equipped
                // (Warchanter Skald), which triggers here and does nothing,
                // as its "if" is asked again on resolution (CR 603.4).
                then: &[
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
                    },
                    Effect::Unattach {
                        target: TargetSpec::Object(&Filter::IsRemembered)
                    },
                ]
            }]
        ),
    ],
);
