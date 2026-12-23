//! Aang, at the Crossroads // Aang, Destined Savior — {2}{G}{W}{U} — Legendary Creature — Human Avatar Ally // Legendary Creature — Avatar Ally
//! Oracle: Flying
//! Oracle: When Aang enters, look at the top five cards of your library. You may put a creature card with mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
//! Oracle: When another creature you control leaves the battlefield, transform Aang at the beginning of the next upkeep.
//! Oracle: Flying
//! Oracle: Land creatures you control have vigilance.
//! Oracle: At the beginning of combat on your turn, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
//! Set: TLA #203 — Avatar: The Last Airbender | Scryfall ID: fea89ca0-8070-4f28-9851-994314f9d248 | Oracle ID: 96e5d4a1-e59f-4140-823f-a17e15ee5d8d
//! Face: Aang, at the Crossroads — {2}{G}{W}{U} — Legendary Creature — Human Avatar Ally
//! Face: Aang, Destined Savior —  — Legendary Creature — Avatar Ally
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AANG_AT_THE_CROSSROADS,
    oracle_id = "96e5d4a1-e59f-4140-823f-a17e15ee5d8d",
    scryfall_id = "fea89ca0-8070-4f28-9851-994314f9d248",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Aang, at the Crossroads",
            mana_cost = mana!("{2}{G}{W}{U}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[
                subtypes::creature::HUMAN,
                subtypes::creature::AVATAR,
                subtypes::creature::ALLY
            ],
            power = Some(3),
            toughness = Some(3),
            keywords = KeywordSet::FLYING,
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::LookAtTopFind {
                        found: Find::BATTLEFIELD,
                        count: 5,
                        filter: &Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(4)]),
                        random: true
                    }]
                ),
                triggered!(
                    Trigger::LeavesBattlefield(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
                    &[Effect::TransformSourceAtNextUpkeep]
                )
            ]
        ),
        face!(
            name = "Aang, Destined Savior",
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::AVATAR, subtypes::creature::ALLY],
            power = Some(4),
            toughness = Some(4),
            color_indicator = ColorSet::EMPTY,
            castable_from_hand = false,
            keywords = KeywordSet::FLYING,
            abilities = &[
                static_ability!(
                    Filter::And(&[Filter::LAND, Filter::CREATURE, Filter::ControlledByYou]),
                    Modifier::AddKeyword(KeywordSet::VIGILANCE)
                ),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::CombatBegin,
                        whose: PlayerRel::You
                    },
                    &[Effect::Earthbend(2)],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND)))
                )
            ]
        )
    ],
);
