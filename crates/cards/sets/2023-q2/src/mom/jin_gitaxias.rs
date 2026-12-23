//! Jin-Gitaxias // The Great Synthesis — {3}{U}{U} — Legendary Creature — Phyrexian Praetor // Enchantment — Saga
//! Oracle: Ward {2}
//! Oracle: Whenever you cast a noncreature spell with mana value 3 or greater, draw a card.
//! Oracle: {3}{U}: Exile Jin-Gitaxias, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you have seven or more cards in hand.
//! Oracle: (As this Saga enters and after your draw step, add a lore counter.)
//! Oracle: I — Draw cards equal to the number of cards in your hand. You have no maximum hand size for as long as you control this Saga.
//! Oracle: II — Return all non-Phyrexian creatures to their owners' hands.
//! Oracle: III — You may cast any number of spells from your hand without paying their mana costs. Exile this Saga, then return it to the battlefield (front face up).
//! Set: MOM #65 — March of the Machine | Scryfall ID: 41c83142-b948-4ee5-a486-41306d2bb411 | Oracle ID: b70c3adb-64ba-49ea-bcf6-6406a58cb453
//! Face: Jin-Gitaxias — {3}{U}{U} — Legendary Creature — Phyrexian Praetor
//! Face: The Great Synthesis —  — Enchantment — Saga
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WEIGHTY_NONCREATURE_SPELL: Filter = Filter::And(&[
    Filter::NONCREATURE,
    Filter::CmcAtLeast(3),
    Filter::ControlledByYou,
]);

static NON_PHYREXIAN_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::PHYREXIAN)),
]);

card!(
    index = index::JIN_GITAXIAS,
    oracle_id = "b70c3adb-64ba-49ea-bcf6-6406a58cb453",
    scryfall_id = "41c83142-b948-4ee5-a486-41306d2bb411",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Jin-Gitaxias",
            mana_cost = mana!("{3}{U}{U}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::PRAETOR],
            power = Some(5),
            toughness = Some(5),
            abilities = &[
                AbilityDef::Ward { mana: 2 },
                triggered!(
                    Trigger::SpellCast(&WEIGHTY_NONCREATURE_SPELL),
                    &[Effect::draw(1)]
                ),
                activated!(
                    cost!("{3}{U}"),
                    &[Effect::ExileSelfReturnAsFace {
                        face: 1,
                        owner_control: true
                    }],
                    timing = ActivationTiming::SorcerySpeed,
                    condition = Some(Condition::AmountAtLeast(
                        Amount::HandSize(PlayerRel::You),
                        7
                    ))
                ),
            ],
        ),
        face!(
            name = "The Great Synthesis",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::SAGA],
            color_indicator = ColorSet::from_slice(&[Color::Blue]),
            castable_from_hand = false,
            abilities = &[
                chapter!(
                    1,
                    &[
                        Effect::DrawCards {
                            amount: Amount::HandSize(PlayerRel::You)
                        },
                        Effect::continuous(
                            &Filter::Any,
                            Modifier::NoMaxHandSize,
                            Duration::WhileYouControlSource
                        )
                    ]
                ),
                chapter!(
                    2,
                    &[Effect::ReturnAllToHand {
                        filter: &NON_PHYREXIAN_CREATURE,
                        opponents_only: false
                    }]
                ),
                chapter!(
                    3,
                    &[
                        Effect::Play {
                            source: PlaySource::Zone {
                                zone: ZoneRef::Hand,
                                owner: PlayerRel::You
                            },
                            filter: &Filter::NONLAND,
                            controller: PlayerRel::You,
                            count: PlayCount::All,
                            cost: PlayCostMode::WithoutPayingManaCost,
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        },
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
