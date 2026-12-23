//! Plargg, Dean of Chaos // Augusta, Dean of Order as rules revision 5 holds
//! it: of the permanents chosen to be tapped only the first is. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REVEAL_UNTIL1: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY)),
    Filter::CmcAtMost(3),
]);

static TAP_CHOICE2: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::PLARGG_DEAN_OF_CHAOS,
    oracle_id = "a0e85762-e433-4a23-bbee-69daeebb5898",
    scryfall_id = "5bd9b5cf-f018-48af-a081-995ce8ecc539",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Plargg, Dean of Chaos",
            mana_cost = mana!("{1}{R}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::ORC, subtypes::creature::SHAMAN],
            power = Some(2),
            toughness = Some(2),
            abilities = &[
                activated!(cost!(TapSelf, Discard(&Filter::Any)), &[Effect::draw(1)]),
                activated!(
                    cost!("{4}{R}", TapSelf),
                    &[Effect::CaptureAffected {
                        first: &[Effect::RevealUntilThen {
                            library: PlayerRel::You,
                            filter: &REVEAL_UNTIL1,
                            count: Amount::Fixed(1),
                            max_revealed: None,
                            exile_while_revealing: false,
                            found: RevealUntilFound::StayInLibrary,
                            rest: RevealUntilRest::StayInLibrary,
                            then: &[]
                        }],
                        then: &[
                            Effect::Play {
                                source: PlaySource::Subject(TargetSpec::EventObject),
                                filter: &Filter::NONLAND,
                                controller: PlayerRel::You,
                                count: PlayCount::One,
                                cost: PlayCostMode::WithoutPayingManaCost,
                                cast_only: true,
                                copy: false,
                                exile_instead_of_graveyard: false,
                                optional: true
                            },
                            Effect::ChooseCardEx {
                                chooser: PlayerRel::You,
                                zone: ChooseZone::Remembered,
                                filter: &Filter::InZone(ZoneRef::Library),
                                min: 0,
                                max: Amount::Fixed(0),
                                reveal_chosen: false,
                                movement: ChooseMove::None,
                                not_chosen_movement: ChooseMove::BottomOfLibraryRandom,
                                then: &[],
                                for_unchosen: &[]
                            }
                        ]
                    }]
                ),
            ],
        ),
        face!(
            name = "Augusta, Dean of Order",
            mana_cost = mana!("{2}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
            power = Some(1),
            toughness = Some(3),
            abilities = &[
                static_ability!(
                    Filter::And(&[
                        Filter::CREATURE,
                        Filter::Tapped,
                        Filter::ControlledByYou,
                        Filter::Another
                    ]),
                    Modifier::ModifyPT(1, 0)
                ),
                static_ability!(
                    Filter::And(&[
                        Filter::CREATURE,
                        Filter::Untapped,
                        Filter::ControlledByYou,
                        Filter::Another
                    ]),
                    Modifier::ModifyPT(0, 1)
                ),
                triggered!(
                    Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
                    &[
                        Effect::UntapAll {
                            filter: &Filter::YOUR_CREATURE
                        },
                        Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Battlefield,
                            filter: &TAP_CHOICE2,
                            min: 0,
                            max: Amount::Fixed(255),
                            reveal_chosen: false,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::None,
                            then: &[Effect::TapEventObject],
                            for_unchosen: &[]
                        }
                    ]
                ),
            ],
        ),
    ],
);
