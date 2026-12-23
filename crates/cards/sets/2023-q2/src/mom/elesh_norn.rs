//! Elesh Norn // The Argent Etchings — {2}{W}{W} — Legendary Creature — Phyrexian Praetor // Enchantment — Saga
//! Oracle: Vigilance
//! Oracle: Whenever a source an opponent controls deals damage to you or a permanent you control, that source's controller loses 2 life unless they pay {1}.
//! Oracle: {2}{W}, Sacrifice three other creatures: Exile Elesh Norn, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
//! Oracle: (As this Saga enters and after your draw step, add a lore counter.)
//! Oracle: I — Incubate 2 five times, then transform all Incubator tokens you control.
//! Oracle: II — Creatures you control get +1/+1 and gain double strike until end of turn.
//! Oracle: III — Destroy all other permanents except for artifacts, lands, and Phyrexians. Exile this Saga, then return it to the battlefield (front face up).
//! Set: MOM #12 — March of the Machine | Scryfall ID: d8999135-ddb1-4e4c-b885-e25f23dac3d3 | Oracle ID: 650ed75c-20b0-45b8-a4d4-813e0369aaf1
//! Face: Elesh Norn — {2}{W}{W} — Legendary Creature — Phyrexian Praetor
//! Face: The Argent Etchings —  — Enchantment — Saga
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);
static YOUR_INCUBATORS: Filter = Filter::And(&[
    Filter::IsToken,
    Filter::HasSubtype(subtypes::artifact::INCUBATOR),
    Filter::ControlledByYou,
]);
static THE_IMPERFECT: Filter = Filter::And(&[
    Filter::Another,
    Filter::Not(&Filter::ARTIFACT),
    Filter::Not(&Filter::LAND),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::PHYREXIAN)),
]);

card!(
    index = index::ELESH_NORN,
    oracle_id = "650ed75c-20b0-45b8-a4d4-813e0369aaf1",
    scryfall_id = "d8999135-ddb1-4e4c-b885-e25f23dac3d3",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Elesh Norn",
            mana_cost = mana!("{2}{W}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::PRAETOR],
            power = Some(3),
            toughness = Some(5),
            abilities = &[
                triggered!(
                    Trigger::DamageAtOnce {
                        source: &Filter::ControlledByOpponent,
                        to: DealtTo::PlayerOrPermanent(PlayerRel::You, &Filter::ControlledByYou),
                        combat: None,
                        once: OncePer::Deal
                    },
                    &[Effect::PlayerMayPayOr {
                        player: PlayerRel::EventSourceController,
                        mana: Amount::Fixed(1),
                        effect: &Effect::LoseLife {
                            amount: Amount::Fixed(2),
                            target: PlayerRel::EventSourceController
                        }
                    }]
                ),
                activated!(
                    cost!(
                        "{2}{W}",
                        Sacrifice(&OTHER_CREATURE),
                        Sacrifice(&OTHER_CREATURE),
                        Sacrifice(&OTHER_CREATURE)
                    ),
                    &[Effect::ExileSelfReturnAsFace {
                        face: 1,
                        owner_control: true
                    }],
                    timing = ActivationTiming::SorcerySpeed
                ),
            ],
        ),
        face!(
            name = "The Argent Etchings",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::SAGA],
            abilities = &[
                chapter!(
                    1,
                    &[
                        Effect::Repeat {
                            times: Amount::Fixed(5),
                            effects: &[Effect::Incubate {
                                who: PlayerRel::You,
                                count: Amount::Fixed(2)
                            }]
                        },
                        Effect::SetState {
                            subject: StateSubject::BattlefieldFilter(&YOUR_INCUBATORS),
                            transition: StateTransition::Transform,
                            if_cant: &[]
                        },
                    ]
                ),
                chapter!(
                    2,
                    &[Effect::PumpFilter {
                        filter: &Filter::YOUR_CREATURE,
                        controlled_by: None,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                        keywords: KeywordSet::DOUBLE_STRIKE,
                        duration: Duration::UntilEndOfTurn
                    }]
                ),
                chapter!(
                    3,
                    &[
                        Effect::DestroyAll {
                            filter: &THE_IMPERFECT,
                            no_regen: false
                        },
                        Effect::ExileSelfReturnAsFace {
                            face: 0,
                            owner_control: false
                        },
                    ]
                ),
            ],
            castable_from_hand = false,
        ),
    ],
);
