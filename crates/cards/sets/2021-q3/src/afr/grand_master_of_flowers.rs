//! Grand Master of Flowers — {2}{W}{W} — Legendary Planeswalker — Bahamut
//! Oracle: As long as Grand Master of Flowers has seven or more loyalty counters on him, he's a 7/7 Dragon God creature with flying and indestructible.
//! Oracle: +1: Target creature without first strike, double strike, or vigilance can't attack or block until your next turn.
//! Oracle: +1: Search your library and/or graveyard for a card named Monk of the Open Hand, reveal it, and put it into your hand. If you search your library this way, shuffle.
//! Set: AFR #17 — Adventures in the Forgotten Realms | Scryfall ID: 8ca4ffff-404e-4e8e-8fd6-4e64d4828fc7 | Oracle ID: 1f3dbc53-4075-40b8-b70d-ce74d3ff5f6d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static UNREADY_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FIRST_STRIKE)),
    Filter::Not(&Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE)),
    Filter::Not(&Filter::HasKeyword(KeywordSet::VIGILANCE)),
]);

static MONK: Filter = Filter::Named("Monk of the Open Hand");

card!(
    index = index::GRAND_MASTER_OF_FLOWERS,
    oracle_id = "1f3dbc53-4075-40b8-b70d-ce74d3ff5f6d",
    scryfall_id = "8ca4ffff-404e-4e8e-8fd6-4e64d4828fc7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Grand Master of Flowers",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::BAHAMUT],
        loyalty = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::BecomeTypes {
                types: TypeSet::CREATURE,
                subtypes: &[subtypes::creature::DRAGON, subtypes::creature::GOD]
            },
            condition = Some(Condition::CountersOnSelf(CounterKind::Loyalty, 7))
        ),
        static_ability!(
            Filter::This,
            Modifier::SetPT(7, 7),
            condition = Some(Condition::CountersOnSelf(CounterKind::Loyalty, 7))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING.union(KeywordSet::INDESTRUCTIBLE)),
            condition = Some(Condition::CountersOnSelf(CounterKind::Loyalty, 7))
        ),
        loyalty!(
            1,
            &[
                Effect::ModifyTargets {
                    modifier: Modifier::CantAttack,
                    duration: Duration::UntilYourNextTurn
                },
                Effect::ModifyTargets {
                    modifier: Modifier::CantBlock(&Filter::Any),
                    duration: Duration::UntilYourNextTurn
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&UNREADY_CREATURE)))
        ),
        loyalty!(
            1,
            &[Effect::SearchLibraryOrGraveyard {
                filter: &MONK,
                find: &Find::HAND
            }]
        ),
    ],
);
