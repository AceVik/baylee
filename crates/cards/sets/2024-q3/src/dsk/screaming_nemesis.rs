//! Screaming Nemesis — {2}{R} — Creature — Spirit
//! Oracle: Haste
//! Oracle: Whenever this creature is dealt damage, it deals that much damage to any other target. If a player is dealt damage this way, they can't gain life for the rest of the game.
//! Set: DSK #157 — Duskmourn: House of Horror | Scryfall ID: ce35e6fb-ff54-44c4-a216-7ddd37f46882 | Oracle ID: fcb7c93c-46ab-49b5-a6e0-35d73f3be8f0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANY_OTHER: Filter = Filter::And(&[
    Filter::HasType(
        TypeSet::CREATURE
            .union(TypeSet::PLANESWALKER)
            .union(TypeSet::BATTLE),
    ),
    Filter::Another,
]);

card!(
    index = index::SCREAMING_NEMESIS,
    oracle_id = "fcb7c93c-46ab-49b5-a6e0-35d73f3be8f0",
    scryfall_id = "ce35e6fb-ff54-44c4-a216-7ddd37f46882",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Screaming Nemesis",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::DealtDamage(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::DealDamage {
                amount: Amount::EventAmount,
                target: TargetSpec::PlayerOrObject(&ANY_OTHER)
            }],
            then: &[Effect::continuous(
                &Filter::Any,
                Modifier::PlayersCantGainLife(PlayerRel::RememberedPlayer),
                Duration::Indefinitely
            )]
        }],
        targets = Some(TargetReq::one(TargetSpec::PlayerOrObject(&ANY_OTHER)))
    ),],
);
