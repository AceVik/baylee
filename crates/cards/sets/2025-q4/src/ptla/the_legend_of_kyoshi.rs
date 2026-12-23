//! The Legend of Kyoshi // Avatar Kyoshi — {4}{G}{G} — Enchantment — Saga // Legendary Creature — Avatar
//! Oracle: (As this Saga enters and after your draw step, add a lore counter.)
//! Oracle: I — Draw cards equal to the greatest power among creatures you control.
//! Oracle: II — Earthbend X, where X is the number of cards in your hand. That land becomes an Island in addition to its other types.
//! Oracle: III — Exile this Saga, then return it to the battlefield transformed under your control.
//! Oracle: Lands you control have trample and hexproof.
//! Oracle: {T}: Add X mana of any one color, where X is the greatest power among creatures you control.
//! Set: TLA #186 — Avatar: The Last Airbender | Scryfall ID: 4887ce64-7c98-4bd7-95db-0c43ab71cc6e | Oracle ID: e41e8754-028c-4399-b530-de9e134d04b0
//! Face: The Legend of Kyoshi — {4}{G}{G} — Enchantment — Saga
//! Face: Avatar Kyoshi —  — Legendary Creature — Avatar
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THE_LEGEND_OF_KYOSHI,
    oracle_id = "e41e8754-028c-4399-b530-de9e134d04b0",
    scryfall_id = "4887ce64-7c98-4bd7-95db-0c43ab71cc6e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "The Legend of Kyoshi",
            mana_cost = mana!("{4}{G}{G}"),
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::SAGA],
            abilities = &[
                chapter!(
                    1,
                    &[Effect::DrawCards {
                        amount: Amount::GreatestPowerAmong(&Filter::YOUR_CREATURE)
                    }]
                ),
                chapter!(
                    2,
                    &[
                        Effect::Earthbend(0),
                        Effect::AddCounter {
                            kind: CounterKind::P1P1,
                            amount: Amount::HandSize(PlayerRel::You)
                        },
                        Effect::AddTempModifier {
                            target: TargetSpec::Object(&Filter::YOUR_LAND),
                            modifier: Modifier::AddSubtype(subtypes::land::ISLAND),
                            duration: Duration::Indefinitely
                        }
                    ],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND)))
                ),
                chapter!(
                    3,
                    &[Effect::ExileSelfReturnAsFace {
                        face: 1,
                        owner_control: false
                    }]
                ),
            ],
        ),
        face!(
            name = "Avatar Kyoshi",
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::AVATAR],
            power = Some(5),
            toughness = Some(4),
            castable_from_hand = false,
            abilities = &[
                static_ability!(
                    Filter::YOUR_LAND,
                    Modifier::AddKeyword(KeywordSet::TRAMPLE.union(KeywordSet::HEXPROOF))
                ),
                mana_ability!(&[Effect::mana_choice_dynamic(
                    ALL_MANA_COLORS,
                    Amount::GreatestPowerAmong(&Filter::YOUR_CREATURE)
                )]),
            ],
        ),
    ],
);
