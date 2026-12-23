//! Flame Burst — {1}{R} — Instant
//! Oracle: Flame Burst deals X damage to any target, where X is 2 plus the number of cards named Flame Burst in all graveyards.
//! Set: ODY #194 — Odyssey | Scryfall ID: 64bbd438-7df2-4d7b-88ad-4531ebaf3931 | Oracle ID: 37e44e1c-481d-4f5d-b76b-036f40e9124e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// 2 plus the cards named Flame Burst in everybody's graveyards; the spell itself is still on the
/// stack as it resolves (CR 608.2m).
static COPIES: Amount = Amount::Plus {
    base: &Amount::CountOf {
        filter: &Filter::Named("Flame Burst"),
        zone: ZoneSel::GraveyardAll,
    },
    offset: 2,
};

card!(
    index = index::FLAME_BURST,
    oracle_id = "37e44e1c-481d-4f5d-b76b-036f40e9124e",
    scryfall_id = "64bbd438-7df2-4d7b-88ad-4531ebaf3931",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flame Burst",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: COPIES,
            target: TargetSpec::AnyTarget
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    ),],
);
