//! [`Effect::PlayRemembered`](baylee_cards_dsl::Effect::PlayRemembered):
//! what a permission to play the cards just exiled is worth, per card.

use baylee_cards_dsl::{AltCastPrice, AltCastZones, PlayerRel, ZonePlayGrant};

/// A card that may be cast for nothing is worth most, one with a surcharge
/// least. Given to the owners it helps whoever lost the card, which is an
/// opponent when the card was well chosen.
pub(super) fn worth(grant: &ZonePlayGrant, limit: Option<u8>) -> i64 {
    if limit == Some(0) {
        return 0;
    }
    let each = match grant.price {
        AltCastPrice::Mana(cost) if cost == baylee_core::mana::ManaCost::ZERO => 240,
        AltCastPrice::Normal => 140,
        AltCastPrice::Mana(_)
        | AltCastPrice::PayLifeEqualToManaValue
        | AltCastPrice::NormalPlus(_) => 110,
    };
    match (grant.who, grant.zones) {
        (PlayerRel::You, _) => each,
        (_, AltCastZones::OwnExile) => -each / 2,
        _ => 0,
    }
}
