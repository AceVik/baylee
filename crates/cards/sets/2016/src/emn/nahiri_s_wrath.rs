//! Nahiri's Wrath — {2}{R} — Sorcery
//! Oracle: As an additional cost to cast this spell, discard X cards.
//! Oracle: Nahiri's Wrath deals damage equal to the total mana value of the discarded cards to each of up to X target creatures and/or planeswalkers.
//! Set: EMN #137 — Eldritch Moon | Scryfall ID: 1e6cb8b0-e3a5-4a94-845d-3b286aa392ac | Oracle ID: 420091b5-b966-4233-877d-e9143481e97e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NAHIRI_S_WRATH,
    oracle_id = "420091b5-b966-4233-877d-e9143481e97e",
    scryfall_id = "1e6cb8b0-e3a5-4a94-845d-3b286aa392ac",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nahiri's Wrath",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
        mandatory_additional_costs = &[CostPart::DiscardX(&Filter::Any)],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::DiscardedManaValue,
            target: TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER)
        }],
        targets = Some(TargetReq::up_to_x(TargetSpec::Object(
            &Filter::CREATURE_OR_PLANESWALKER
        )))
    ),],
);
