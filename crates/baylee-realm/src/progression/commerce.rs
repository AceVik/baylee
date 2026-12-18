//! Vendor sales. Check the entire credit before removing any property.
use baylee_world_protocol::{
    Character, Item, Notice, Npc, NpcRole,
    rpg::economy::{card_sale_price, item_sale_price},
};

#[cfg(test)]
mod tests;

fn payout(c: &Character, npc: &Npc, price: u16, count: u8) -> Result<u32, Notice> {
    if npc.role != NpcRole::Merchant || price == 0 || count == 0 {
        return Err(Notice::Unavailable);
    }
    c.gold
        .checked_add(u32::from(price) * u32::from(count))
        .ok_or(Notice::Unavailable)
}

pub(crate) fn sell(
    c: &mut Character,
    npc: &Npc,
    slot: u8,
    item: Item,
    count: u8,
) -> Result<(), Notice> {
    let gold = payout(c, npc, item_sale_price(c, item), count)?;
    if !c.withdraw(slot, item, count) {
        return Err(Notice::Unavailable);
    }
    c.gold = gold;
    Ok(())
}

pub(crate) fn sell_card(c: &mut Character, npc: &Npc, index: u16) -> Result<(), Notice> {
    let gold = payout(c, npc, card_sale_price(c, index), 1)?;
    if !c.sell_card(index) {
        return Err(Notice::Unavailable);
    }
    c.gold = gold;
    Ok(())
}
