//! Corpse Explosion — {1}{B}{R} — Sorcery
//! Oracle: As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Oracle: Corpse Explosion deals damage equal to the exiled card's power to each creature and each planeswalker.
//! Set: SNC #179 — Streets of New Capenna | Scryfall ID: c700eff3-138b-4d4c-ba36-58b98986168c | Oracle ID: ab715312-0103-4681-b559-520026abd350
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CORPSE_EXPLOSION,
    oracle_id = "ab715312-0103-4681-b559-520026abd350",
    scryfall_id = "c700eff3-138b-4d4c-ba36-58b98986168c",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Corpse Explosion",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::SORCERY,
        mandatory_additional_costs = &[CostPart::ExileFromGraveyard(&Filter::CREATURE)],
    ),],
    abilities = &[spell!(&[Effect::DealDamageEach {
        amount: Amount::OfCardsInZone {
            what: CardsNumber::TotalPower,
            zone: ZoneSel::LinkedExile,
            filter: &Filter::Any,
        },
        filter: &Filter::CREATURE_OR_PLANESWALKER,
    }]),],
);
