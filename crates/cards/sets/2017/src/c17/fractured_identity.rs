//! Fractured Identity — {3}{W}{U} — Sorcery
//! Oracle: Exile target nonland permanent. Each player other than its controller creates a token that's a copy of it.
//! Set: C17 #37 — Commander 2017 | Scryfall ID: b2f73f5d-1aad-48c2-9e74-5f7bdd87900f | Oracle ID: 1515b0c2-1b55-4cd4-ad81-fb6b1f3e8188
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FRACTURED_IDENTITY,
    oracle_id = "1515b0c2-1b55-4cd4-ad81-fb6b1f3e8188",
    scryfall_id = "b2f73f5d-1aad-48c2-9e74-5f7bdd87900f",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fractured Identity",
        mana_cost = mana!("{3}{W}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::exile(TargetSpec::Object(&Filter::NONLAND)),
            Effect::CreateTokenCopy {
                target: TargetSpec::Object(&Filter::NONLAND),
                controller: PlayerRel::OtherThan(Whose::ControllerOfTarget),
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONLAND)))
    ),],
);
