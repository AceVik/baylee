//! Corpse Cobble — {U}{B} — Instant
//! Oracle: As an additional cost to cast this spell, sacrifice any number of creatures.
//! Oracle: Create an X/X blue and black Zombie creature token with menace, where X is the total power of the sacrificed creatures.
//! Oracle: Flashback {3}{U}{B} (You may cast this card from your graveyard for its flashback cost and any additional costs. Then exile it.)
//! Set: MID #214 — Innistrad: Midnight Hunt | Scryfall ID: dfe4f48d-179a-47d7-aed6-9751dd2f7d8c | Oracle ID: 5b0b6c8f-472a-4ee2-8368-3b17a2df498d
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::CORPSE_COBBLE,
    oracle_id = "5b0b6c8f-472a-4ee2-8368-3b17a2df498d",
    scryfall_id = "dfe4f48d-179a-47d7-aed6-9751dd2f7d8c",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Corpse Cobble",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::INSTANT,
        flashback = Some(mana!("{3}{U}{B}")),
        mandatory_additional_costs = &[CostPart::SacrificeX(&Filter::YOUR_CREATURE)],
    ),],
    abilities = &[spell!(&[Effect::CreateTokenSized {
        token: &generated_tokens::ZOMBIE_X_X_BLUE_BLACK_MENACE,
        amount: Amount::Fixed(1),
        power: Amount::SacrificedTotalPower,
        toughness: Amount::SacrificedTotalPower,
        who: PlayerRel::You,
        tapped: false,
        attacking: false,
        haste_until_eot: false,
        cleanup: CopyCleanup::None
    }]),],
);
