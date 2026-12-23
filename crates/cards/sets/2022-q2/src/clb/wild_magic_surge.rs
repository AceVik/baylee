//! Wild Magic Surge — {R}{R} — Instant
//! Oracle: Destroy target permanent an opponent controls. Its controller reveals cards from the top of their library until they reveal a permanent card that shares a card type with that permanent. They put that card onto the battlefield and the rest on the bottom of their library in a random order.
//! Set: CLB #206 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: c4c89d88-9d40-46b6-bee0-6bc2e2ca8ba1 | Oracle ID: 41d16975-d6c0-4343-bea2-4f360ead9a1c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static KINDRED_PERMANENT: Filter = Filter::And(&[
    Filter::HasType(
        TypeSet::ARTIFACT
            .union(TypeSet::BATTLE)
            .union(TypeSet::CREATURE)
            .union(TypeSet::ENCHANTMENT)
            .union(TypeSet::LAND)
            .union(TypeSet::PLANESWALKER),
    ),
    Filter::SharesCardTypeWithRemembered,
]);

card!(
    index = index::WILD_MAGIC_SURGE,
    oracle_id = "41d16975-d6c0-4343-bea2-4f360ead9a1c",
    scryfall_id = "c4c89d88-9d40-46b6-bee0-6bc2e2ca8ba1",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wild Magic Surge",
        mana_cost = mana!("{R}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::RememberTargetsThen {
            then: &[
                Effect::destroy(TargetSpec::Object(&Filter::ControlledByOpponent)),
                Effect::RevealUntilThen {
                    library: PlayerRel::RememberedController,
                    filter: &KINDRED_PERMANENT,
                    count: Amount::Fixed(1),
                    max_revealed: None,
                    exile_while_revealing: false,
                    found: RevealUntilFound::Battlefield {
                        tapped: false,
                        under_your_control: false
                    },
                    rest: RevealUntilRest::BottomRandom,
                    then: &[]
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ControlledByOpponent
        )))
    ),],
);
