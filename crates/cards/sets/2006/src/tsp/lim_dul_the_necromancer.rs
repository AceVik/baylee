//! Lim-Dûl the Necromancer — {5}{B}{B} — Legendary Creature — Human Wizard
//! Oracle: Whenever a creature an opponent controls dies, you may pay {1}{B}. If you do, return that card to the battlefield under your control. If it's a creature, it's a Zombie in addition to its other creature types.
//! Oracle: {1}{B}: Regenerate target Zombie.
//! Set: TSP #114 — Time Spiral | Scryfall ID: b8a3cdfe-0289-474b-b9c4-07e8c6588ec5 | Oracle ID: 820052b3-d217-4b30-acc4-fa5af7465e9e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ZOMBIE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
]);
static RETURNED_CREATURE: Filter = Filter::And(&[Filter::IsRemembered, Filter::CREATURE]);
static OTHER_CARD_THERE: Filter = Filter::And(&[
    Filter::Not(&Filter::CREATURE),
    Filter::InZone(ZoneRef::Graveyard),
]);

card!(
    index = index::LIM_DUL_THE_NECROMANCER,
    oracle_id = "820052b3-d217-4b30-acc4-fa5af7465e9e",
    scryfall_id = "b8a3cdfe-0289-474b-b9c4-07e8c6588ec5",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lim-Dûl the Necromancer",
        mana_cost = mana!("{5}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::OPPONENT_CREATURE),
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{1}{B}"),
                effects: &[
                    // "It's a Zombie" is so as it enters (CR 611.2e).
                    Effect::IfEventObjectMatches {
                        filter: &Filter::CREATURE,
                        then: &[Effect::MoveAndModify {
                            subject: MoveSubject::Target(TargetSpec::EventObject),
                            expected_origin: Some(ZoneRef::Graveyard),
                            blink: false,
                            owner_control: false,
                            tapped: false,
                            face: None,
                            counters: None,
                            modifiers: &[Modifier::AddSubtype(subtypes::creature::ZOMBIE)],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
                        }]
                    },
                    // A card that is no creature card returns too: a land that was
                    // animated when it died.
                    Effect::IfEventObjectMatches {
                        filter: &OTHER_CARD_THERE,
                        then: &[Effect::CaptureAffected {
                            first: &[Effect::reanimate(TargetSpec::EventObject)],
                            then: &[Effect::ModifyFilter {
                                filter: &RETURNED_CREATURE,
                                controlled_by: None,
                                modifier: Modifier::AddSubtype(subtypes::creature::ZOMBIE),
                                duration: Duration::Indefinitely
                            }]
                        }]
                    }
                ]
            }]
        ),
        activated!(
            cost!("{1}{B}"),
            &[Effect::regenerate(TargetSpec::Object(&ZOMBIE))],
            target = Some(TargetSpec::Object(&ZOMBIE))
        ),
    ],
);
