//! Mind Extraction — {2}{B} — Sorcery
//! Oracle: As an additional cost to cast this spell, sacrifice a creature.
//! Oracle: Target player reveals their hand and discards all cards of each of the sacrificed creature's colors.
//! Set: APC #42 — Apocalypse | Scryfall ID: 7d77ddcc-e66b-4036-8a55-ec42953918d1 | Oracle ID: 0077740a-528b-4ee3-b331-fac321b95302
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_ITS_COLORS: Filter = Filter::Shares(Shared::Color, SharedWith::PaidForCost);

card!(
    index = index::MIND_EXTRACTION,
    oracle_id = "0077740a-528b-4ee3-b331-fac321b95302",
    scryfall_id = "7d77ddcc-e66b-4036-8a55-ec42953918d1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mind Extraction",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
        mandatory_additional_costs = &[CostPart::Sacrifice(&Filter::YOUR_CREATURE)],
    ),],
    abilities = &[spell!(
        &[
            Effect::RevealHand {
                who: PlayerRel::Chosen
            },
            Effect::DiscardMatching {
                who: PlayerRel::Chosen,
                filter: &OF_ITS_COLORS
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
