//! NPC prices shared by the realm and the Adventure shop.

use super::MAX_SALE_PERCENT;
use crate::{Character, Item, decks, discount};

fn percent_of(base: u16, percent: u16) -> u16 {
    ((u32::from(base) * u32::from(percent) + 50) / 100) as u16
}

fn sale_price(base: u16, bonus: u8) -> u16 {
    base.saturating_add(percent_of(base, u16::from(bonus.min(MAX_SALE_PERCENT))))
}

/// An NPC asks for at least one gold, after reputation and personal discounts.
#[must_use]
pub fn trader_price(hero: &Character, base: u16) -> u16 {
    let reduction = percent_of(
        base,
        (discount(hero) + u16::from(hero.effects().discount_percent)).min(100),
    );
    base.saturating_sub(reduction).max(1)
}

/// An offer always covers the highest possible NPC resale price. This
/// holds if a buyer changes talents or passes the purchase to another hero.
#[must_use]
pub fn offer_price(hero: &Character, item: Item, base: u16) -> u16 {
    let resale = item
        .card()
        .map_or_else(|| item.value(), |index| decks::sale_price(u16::from(index)));
    trader_price(hero, base).max(sale_price(resale, MAX_SALE_PERCENT))
}

/// Gold received per item when selling to a merchant.
#[must_use]
pub fn item_sale_price(hero: &Character, item: Item) -> u16 {
    sale_price(item.value(), hero.effects().sale_percent)
}

/// Gold received for a spare card when selling to a merchant.
#[must_use]
pub fn card_sale_price(hero: &Character, index: u16) -> u16 {
    sale_price(decks::sale_price(index), hero.effects().sale_percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resale_rounds_per_copy_and_caps_the_bonus() {
        assert_eq!(sale_price(18, 15), 21);
        assert_eq!(sale_price(5, 15), 6);
        assert_eq!(sale_price(0, MAX_SALE_PERCENT), 0);
        assert_eq!(sale_price(18, u8::MAX), sale_price(18, MAX_SALE_PERCENT));
    }
}
