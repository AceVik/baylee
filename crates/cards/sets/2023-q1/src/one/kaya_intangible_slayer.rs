//! Kaya, Intangible Slayer — {3}{W}{W}{B}{B} — Legendary Planeswalker — Kaya
//! Oracle: Hexproof
//! Oracle: +2: Each opponent loses 3 life and you gain 3 life.
//! Oracle: 0: You draw two cards. Then each opponent may scry 1.
//! Oracle: −3: Exile target creature or enchantment. If it wasn't an Aura, create a token that's a copy of it, except it's a 1/1 white Spirit creature with flying in addition to its other types.
//! Set: ONE #205 — Phyrexia: All Will Be One | Scryfall ID: 6865b8c7-b260-48e8-a905-64cbf06b7e57 | Oracle ID: 9260ae3d-59bf-4e46-a13e-930754c3f0d2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_OR_ENCHANTMENT: Filter = Filter::Or(&[Filter::CREATURE, Filter::ENCHANTMENT]);
const EXILE_IT: Effect = Effect::exile(TargetSpec::Object(&CREATURE_OR_ENCHANTMENT));

card!(
    index = index::KAYA_INTANGIBLE_SLAYER,
    oracle_id = "9260ae3d-59bf-4e46-a13e-930754c3f0d2",
    scryfall_id = "6865b8c7-b260-48e8-a905-64cbf06b7e57",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kaya, Intangible Slayer",
        mana_cost = mana!("{3}{W}{W}{B}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::KAYA],
        loyalty = Some(6),
        keywords = KeywordSet::HEXPROOF,
    ),],
    abilities = &[
        loyalty!(
            2,
            &[
                Effect::LoseLife {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::EachOpponent
                },
                Effect::gain_life(3)
            ]
        ),
        loyalty!(
            0,
            &[
                Effect::draw(2),
                Effect::ForEachPlayer {
                    players: PlayerRel::EachOpponent,
                    effects: &[Effect::MayDoFor {
                        player: PlayerRel::EventPlayer,
                        effects: &[Effect::PlayerScries {
                            player: PlayerRel::EventPlayer,
                            amount: Amount::Fixed(1)
                        }]
                    }]
                }
            ]
        ),
        loyalty!(
            -3,
            &[Effect::IfTargetMatchesElse {
                filter: &Filter::HasSubtype(subtypes::enchantment::AURA),
                then: &[EXILE_IT],
                otherwise: &[
                    EXILE_IT,
                    Effect::CreateTokenCopy {
                        target: TargetSpec::Object(&CREATURE_OR_ENCHANTMENT),
                        controller: PlayerRel::You,
                        amount: Amount::Fixed(1),
                        mods: &[
                            CopyMod::SetPT(1, 1),
                            CopyMod::SetColor(ColorSet::from_slice(&[Color::White])),
                            CopyMod::AddType(TypeSet::CREATURE),
                            CopyMod::AddSubtype(subtypes::creature::SPIRIT),
                            CopyMod::AddKeyword(KeywordSet::FLYING)
                        ],
                        tapped: false,
                        attacking: false,
                        haste_until_eot: false,
                        cleanup: CopyCleanup::None
                    }
                ]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&CREATURE_OR_ENCHANTMENT)))
        ),
    ],
);
