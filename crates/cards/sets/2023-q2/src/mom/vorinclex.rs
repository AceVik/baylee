//! Vorinclex // The Grand Evolution — {3}{G}{G} — Legendary Creature — Phyrexian Praetor // Enchantment — Saga
//! Oracle: Reach, trample
//! Oracle: When Vorinclex enters, search your library for up to two Forest cards, reveal them, put them into your hand, then shuffle.
//! Oracle: {6}{G}{G}: Exile Vorinclex, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
//! Oracle: (As this Saga enters and after your draw step, add a lore counter.)
//! Oracle: I — Mill ten cards. Put up to two creature cards from among the milled cards onto the battlefield.
//! Oracle: II — Distribute seven +1/+1 counters among any number of target creatures you control.
//! Oracle: III — Until end of turn, creatures you control gain "{1}: This creature fights target creature you don't control." Exile this Saga, then return it to the battlefield (front face up).
//! Set: MOM #213 — March of the Machine | Scryfall ID: e24b5289-d3b5-4b4d-bb37-69bf2c3b48bc | Oracle ID: 166e5680-b8cf-47da-bcae-3591367c5fb4
//! Face: Vorinclex — {3}{G}{G} — Legendary Creature — Phyrexian Praetor
//! Face: The Grand Evolution —  — Enchantment — Saga
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FOREST: Filter = Filter::HasSubtype(subtypes::land::FOREST);

static NOT_YOURS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

static FIGHTS: AbilityDef = activated!(
    cost!("{1}"),
    &[Effect::Fight {
        fighter: TargetSlot::This,
        foe: TargetSlot::First
    }],
    target = Some(TargetSpec::Object(&NOT_YOURS))
);

card!(
    index = index::VORINCLEX,
    oracle_id = "166e5680-b8cf-47da-bcae-3591367c5fb4",
    scryfall_id = "e24b5289-d3b5-4b4d-bb37-69bf2c3b48bc",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Vorinclex",
            mana_cost = mana!("{3}{G}{G}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::PRAETOR],
            power = Some(6),
            toughness = Some(6),
            keywords = KeywordSet::REACH.union(KeywordSet::TRAMPLE),
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::SearchLibrary {
                        filter: &FOREST,
                        finds: &[Find::HAND, Find::HAND],
                        optional: true
                    }]
                ),
                activated!(
                    cost!("{6}{G}{G}"),
                    &[Effect::ExileSelfReturnAsFace {
                        face: 1,
                        owner_control: true
                    }],
                    timing = ActivationTiming::SorcerySpeed
                ),
            ],
        ),
        face!(
            name = "The Grand Evolution",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::SAGA],
            color_indicator = ColorSet::from_slice(&[Color::Green]),
            castable_from_hand = false,
            abilities = &[
                chapter!(
                    1,
                    &[Effect::CaptureAffected {
                        first: &[Effect::Mill {
                            amount: Amount::Fixed(10),
                            target: PlayerRel::You
                        }],
                        then: &[Effect::ChooseCard {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Remembered,
                            filter: &Filter::CREATURE,
                            min: 0,
                            max: Amount::Fixed(2),
                            movement: ChooseMove::Battlefield { tapped: false },
                            then: &[]
                        }]
                    }]
                ),
                chapter!(
                    2,
                    &[Effect::PutCountersDivided {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(7)
                    }],
                    targets = Some(TargetReq::up_to(
                        TargetSpec::Object(&Filter::YOUR_CREATURE),
                        u8::MAX
                    ))
                ),
                chapter!(
                    3,
                    &[
                        Effect::continuous(
                            &Filter::YOUR_CREATURE,
                            Modifier::GrantActivatedDefinition(&FIGHTS),
                            Duration::UntilEndOfTurn
                        ),
                        Effect::ExileSelfReturnAsFace {
                            face: 0,
                            owner_control: false
                        }
                    ]
                ),
            ],
        ),
    ],
);
