//! Tergrid, God of Fright // Tergrid's Lantern — {3}{B}{B} — Legendary Creature — God // Legendary Artifact
//! Oracle: Menace
//! Oracle: Whenever an opponent sacrifices a nontoken permanent or discards a permanent card, you may put that card from a graveyard onto the battlefield under your control.
//! Oracle: {T}: Target player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.
//! Oracle: {3}{B}: Untap Tergrid's Lantern.
//! Set: KHM #112 — Kaldheim | Scryfall ID: 14dc88ee-bba9-4625-af0d-89f3762a0ead | Oracle ID: 8485cfaa-1dbf-432b-b5d0-92a6aa6a329b
//! Face: Tergrid, God of Fright — {3}{B}{B} — Legendary Creature — God
//! Face: Tergrid's Lantern — {3}{B} — Legendary Artifact
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONTOKEN: Filter = Filter::Not(&Filter::IsToken);

static PERMANENT_CARD: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

static YOUR_NONLAND: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);

static TAKE_IT: &[Effect] = &[Effect::MayDo {
    effects: &[Effect::GraveyardToBattlefield {
        target: TargetSpec::EventObject,
        owner_control: false,
        counters: None,
    }],
}];

card!(
    index = index::TERGRID_GOD_OF_FRIGHT,
    oracle_id = "8485cfaa-1dbf-432b-b5d0-92a6aa6a329b",
    scryfall_id = "14dc88ee-bba9-4625-af0d-89f3762a0ead",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Tergrid, God of Fright",
            mana_cost = mana!("{3}{B}{B}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::GOD],
            power = Some(4),
            toughness = Some(5),
        ),
        face!(
            name = "Tergrid's Lantern",
            mana_cost = mana!("{3}{B}"),
            types = TypeSet::ARTIFACT,
            supertypes = SupertypeSet::LEGENDARY,
            abilities = &[
                activated!(
                    Cost::TAP,
                    &[Effect::PlayerMayPayOneOfCostsOr {
                        player: PlayerRel::Chosen,
                        costs: &[
                            CostPart::Sacrifice(&YOUR_NONLAND),
                            CostPart::Discard(&Filter::Any)
                        ],
                        otherwise: &[Effect::LoseLife {
                            amount: Amount::Fixed(3),
                            target: PlayerRel::Chosen
                        }]
                    }],
                    target = Some(TargetSpec::AnyPlayer)
                ),
                activated!(cost!("{3}{B}"), &[Effect::UntapSelf]),
            ],
        ),
    ],
    abilities = &[
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::EachOpponent,
                filter: &NONTOKEN
            },
            TAKE_IT
        ),
        triggered!(
            Trigger::Discarded {
                who: PlayerRel::EachOpponent,
                filter: &PERMANENT_CARD
            },
            TAKE_IT
        ),
    ],
);
