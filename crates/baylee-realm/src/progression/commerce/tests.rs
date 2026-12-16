//! Exercise the same character edits used by the coordinator and store.
use super::*;
use crate::progression::{create, equip, purchase};
use baylee_world_engine::World;
use baylee_world_protocol::{
    Appearance, BAG_SIZE,
    Item::{Amber, Band, Boots, Crown, HeroicIntervention, Hood, MoonPetal, Pearl, SunSeal},
    Offer, POUCH_SIZE, Point, Stack, bonus_life, decks, offer_price,
    rpg::{Talent, TalentEdit, xp_for},
};

fn traveller() -> Character {
    create(Appearance::default(), 0, Point::default()).unwrap()
}

fn legacy() -> Character {
    let mut hero = traveller();
    hero.bag.clear();
    hero
}

#[test]
fn new_characters_have_one_pouch_and_cannot_use_an_empty_socket() {
    let mut c = traveller();
    assert_eq!(c.bag, vec![None; 8]);
    give(&mut c, Boots, 8);
    let full = c.clone();
    assert!(!c.grant(Band));
    assert!(!c.move_item(0, 8, 1, Boots));
    assert_eq!(c, full);
    c.bag.resize(48, None);
    assert!(c.valid());
    c.bag.resize(56, None);
    assert!(!c.valid());
}

fn merchant(stock: &[(Item, u16)]) -> Npc {
    let mut npc = World::builtin().unwrap().npc(3).unwrap().1.clone();
    npc.offers = stock
        .iter()
        .map(|&(item, price)| Offer { item, price })
        .collect();
    assert!(npc.valid());
    npc
}

fn give(c: &mut Character, item: Item, copies: usize) {
    for _ in 0..copies {
        assert!(c.grant(item));
    }
    assert!(c.valid());
}

fn stack(item: Item, count: u8) -> Option<Stack> {
    (count != 0).then_some(Stack { item, count })
}

#[test]
fn legacy_receipts_preserve_order_and_skip_worn_items_until_the_first_edit() {
    let mut c = legacy();
    c.inventory = vec![Boots, Crown, Band];
    c.equipped = vec![Crown];
    let receipt = serde_json::to_value(&c).unwrap();
    assert!(receipt.get("bag").is_none());
    assert!(c.valid());
    let slots = c.bag_slots();
    assert_eq!(slots.len(), BAG_SIZE);
    assert_eq!(&slots[..3], &[stack(Boots, 1), stack(Band, 1), None]);
    assert!(!c.can_give(Crown));
    assert!(!c.move_item(1, 7, 1, Crown));
    assert_eq!(serde_json::to_value(&c).unwrap(), receipt);
    assert!(c.move_item(1, 7, 1, Band));
    assert_eq!(c.bag.len(), BAG_SIZE);
    assert_eq!(c.bag[0], stack(Boots, 1));
    assert_eq!(c.bag[1], None);
    assert_eq!(c.bag[7], stack(Band, 1));
    assert_eq!(c.equipped, [Crown]);
    assert!(c.valid());
    let bytes = serde_json::to_vec(&c).unwrap();
    assert_eq!(serde_json::from_slice::<Character>(&bytes).unwrap(), c);
}

#[test]
fn malformed_storage_never_passes_character_validation() {
    let mut c = traveller();
    give(&mut c, Band, 1);
    let valid = c.clone();
    for length in [1, BAG_SIZE - 1, BAG_SIZE + 1] {
        c.bag.resize(length, None);
        assert!(!c.valid());
    }
    c.clone_from(&valid);
    for bad in [
        None,
        Some(Stack {
            item: Band,
            count: 0,
        }),
        stack(Band, 2),
        stack(Hood, 1),
    ] {
        c.bag[0] = bad;
        assert!(!c.valid());
    }
    c.clone_from(&valid);
    c.inventory.push(Band);
    assert!(!c.valid());
    for (item, count) in [(Amber, 100), (HeroicIntervention, 1)] {
        c.inventory = vec![item];
        c.bag[0] = stack(item, count);
        assert!(!c.valid());
    }
    c.bag.clear();
    assert!(!c.valid()); // An old inventory cannot smuggle a card into a bag.
    c.inventory = Item::ALL
        .into_iter()
        .filter(|i| i.card().is_none())
        .collect();
    assert!(c.inventory.len() > BAG_SIZE);
    assert!(!c.valid());
    c = valid;
    c.cards = vec![1; decks::CARDS.len() - 1];
    assert!(!c.valid());
    c.cards.push(100);
    assert!(!c.valid());
}

#[test]
fn split_swap_and_merge_conserve_every_copy_and_the_unique_item_index() {
    let mut c = legacy();
    give(&mut c, Amber, 9);
    give(&mut c, Boots, 1);
    let original = c.clone();
    assert!(c.move_item(0, 31, 4, Amber));
    assert_eq!(c.bag[0], stack(Amber, 5));
    assert_eq!(c.bag[31], stack(Amber, 4));
    assert!(c.move_item(31, 1, 4, Amber));
    assert_eq!(c.bag[1], stack(Amber, 4));
    assert_eq!(c.bag[31], stack(Boots, 1));
    assert!(c.move_item(1, 0, 3, Amber));
    assert_eq!(c.bag[0], stack(Amber, 8));
    assert_eq!(c.bag[1], stack(Amber, 1));
    assert!(c.move_item(1, 0, 1, Amber));
    assert_eq!(c.bag[1], None);
    assert!(c.move_item(31, 1, 1, Boots));
    assert_eq!(c, original);
}

#[test]
fn invalid_or_replayed_moves_are_atomic_even_at_the_stack_limit() {
    let mut c = traveller();
    give(&mut c, Amber, 101);
    give(&mut c, Band, 1);
    assert_eq!(
        &c.bag[..3],
        &[stack(Amber, 99), stack(Amber, 2), stack(Band, 1)]
    );
    let before = c.clone();
    for (from, to, count, item) in [
        (0, 0, 2, Amber),
        (0, 1, 98, Amber),
        (1, 0, 1, Amber),
        (1, 2, 1, Amber),
        (1, 3, 0, Amber),
        (1, 3, 3, Amber),
        (1, 3, 1, Boots),
        (3, 2, 1, Amber),
        (255, 0, 1, Amber),
        (0, 32, 1, Amber),
    ] {
        assert!(!c.move_item(from, to, count, item));
        assert_eq!(c, before);
    }
    assert!(c.move_item(1, 2, 2, Amber));
    let swapped = c.clone();
    assert!(!c.move_item(1, 2, 2, Amber));
    assert_eq!(c, swapped);
    assert!(c.withdraw(0, Amber, 99));
    give(&mut c, Amber, 1);
    assert_eq!(c.bag[2], stack(Amber, 3)); // Fill the partial stack before a gap.
    assert_eq!(c.bag[0], None);
    assert_eq!(c.inventory, [Amber, Band]);
}

#[test]
fn full_bag_swaps_gear_in_place_but_cannot_unequip_without_space() {
    let mut c = legacy();
    give(&mut c, Hood, 1);
    equip(&mut c, Hood, true).unwrap();
    give(&mut c, Boots, BAG_SIZE - 1);
    give(&mut c, Crown, 1);
    let full = c.clone();
    assert_eq!(equip(&mut c, Hood, false), Err(Notice::BagFull));
    assert!(!c.set_worn(Hood, false, Some(0)));
    assert!(!c.set_worn(Hood, false, Some(255)));
    assert!(!c.grant(Pearl));
    assert_eq!(c, full);
    equip(&mut c, Crown, true).unwrap();
    assert_eq!(c.bag[BAG_SIZE - 1], stack(Hood, 1));
    assert!(c.bag.iter().all(Option::is_some));
    assert_eq!(c.equipped, [Crown]);
    assert_eq!(bonus_life(&c), 2);
    let worn = c.clone();
    equip(&mut c, Crown, true).unwrap();
    assert_eq!(c, worn);
    assert!(c.withdraw(11, Boots, 1));
    assert!(c.set_worn(Crown, false, Some(11)));
    assert_eq!(c.bag[11], stack(Crown, 1));
    assert_eq!(bonus_life(&c), 0);
    assert!(c.valid());
}

#[test]
fn a_sale_can_consume_a_spare_without_removing_the_worn_template() {
    let mut c = traveller();
    let shop = merchant(&[(Band, 5)]);
    give(&mut c, Band, 2);
    equip(&mut c, Band, true).unwrap();
    assert!(c.can_give(Band));
    sell(&mut c, &shop, 1, Band, 1).unwrap();
    assert_eq!(c.gold, 14);
    assert_eq!(c.inventory, [Band]);
    assert_eq!(c.equipped, [Band]);
    assert!(!c.can_give(Band));
    let worn = c.clone();
    assert_eq!(sell(&mut c, &shop, 1, Band, 1), Err(Notice::Unavailable));
    assert_eq!(purchase(&mut c, &shop, Band), Err(Notice::Owned));
    assert_eq!(c, worn);
    equip(&mut c, Band, false).unwrap();
    sell(&mut c, &shop, 0, Band, 1).unwrap();
    assert!(c.inventory.is_empty() && c.equipped.is_empty());
    assert!(c.valid());
}

#[test]
fn stack_sale_pays_exact_quantity_and_removes_only_the_last_index() {
    let shop = merchant(&[(Band, 5)]);
    let mut c = traveller();
    give(&mut c, Amber, 101);
    sell(&mut c, &shop, 0, Amber, 97).unwrap();
    assert_eq!(c.gold, 12 + 97 * 4);
    assert_eq!(&c.bag[..2], &[stack(Amber, 2), stack(Amber, 2)]);
    sell(&mut c, &shop, 1, Amber, 2).unwrap();
    assert_eq!(c.inventory, [Amber]);
    sell(&mut c, &shop, 0, Amber, 2).unwrap();
    assert_eq!(c.gold, 12 + 101 * 4);
    assert!(c.inventory.is_empty());
    assert!(c.valid());
}

#[test]
fn invalid_sales_and_wrong_vendors_leave_every_field_untouched() {
    let shop = merchant(&[(Boots, 12)]);
    let guide = World::builtin().unwrap().npc(1).unwrap().1.clone();
    let mut c = traveller();
    give(&mut c, Amber, 2);
    let key = u16::from(HeroicIntervention.card().unwrap());
    assert!(c.grant_card(key));
    let before = c.clone();
    for (slot, item, count) in [(255, Amber, 1), (0, Amber, 0), (0, Amber, 3), (0, Band, 1)] {
        assert_eq!(
            sell(&mut c, &shop, slot, item, count),
            Err(Notice::Unavailable)
        );
        assert_eq!(c, before);
    }
    assert_eq!(sell_card(&mut c, &shop, u16::MAX), Err(Notice::Unavailable));
    assert_eq!(sell_card(&mut c, &guide, key), Err(Notice::Unavailable));
    assert_eq!(sell(&mut c, &guide, 0, Amber, 2), Err(Notice::Unavailable));
    assert_eq!(purchase(&mut c, &guide, Boots), Err(Notice::Unavailable));
    assert_eq!(purchase(&mut c, &shop, Band), Err(Notice::Unavailable));
    assert_eq!(equip(&mut c, Amber, true), Err(Notice::Unavailable));
    assert_eq!(c, before);
    c.gold = u32::MAX - 4;
    let rich = c.clone();
    assert_eq!(sell(&mut c, &shop, 0, Amber, 2), Err(Notice::Unavailable));
    assert_eq!(sell_card(&mut c, &shop, key), Err(Notice::Unavailable));
    assert_eq!(c, rich);
    sell(&mut c, &shop, 0, Amber, 1).unwrap();
    assert_eq!(c.gold, u32::MAX);
    assert_eq!(c.bag[0], stack(Amber, 1));
}

#[test]
fn discounted_prices_never_let_a_customer_profit_from_immediate_resale() {
    let shop = merchant(&[(SunSeal, 1), (HeroicIntervention, 1), (Amber, 100)]);
    let mut c = traveller();
    c.completed = (1..=10).collect();
    c.victories = 10;
    c.gold = 200;
    assert_eq!(offer_price(&c, SunSeal, 1), 22);
    assert_eq!(offer_price(&c, HeroicIntervention, 1), 6);
    let amber_price = u32::from(offer_price(&c, Amber, 100));
    assert_eq!(amber_price, 81);
    purchase(&mut c, &shop, SunSeal).unwrap();
    purchase(&mut c, &shop, HeroicIntervention).unwrap();
    assert_eq!(c.gold, 172);
    sell(&mut c, &shop, 0, SunSeal, 1).unwrap();
    sell_card(&mut c, &shop, u16::from(HeroicIntervention.card().unwrap())).unwrap();
    assert_eq!(c.gold, 195);
    purchase(&mut c, &shop, Amber).unwrap();
    purchase(&mut c, &shop, Amber).unwrap();
    assert_eq!(c.gold, 195 - 2 * amber_price);
    assert_eq!(c.bag[0], stack(Amber, 2));
    let before = c.clone();
    assert_eq!(purchase(&mut c, &shop, Amber), Err(Notice::Poor));
    assert_eq!(c, before);
    assert!(c.valid());
}

#[test]
fn a_barter_specialist_cannot_profit_by_reselling_another_heros_purchases() {
    let shop = merchant(&[(SunSeal, 1), (HeroicIntervention, 1)]);
    let mut buyer = traveller();
    buyer.gold = 30;
    let mut seller = traveller();
    seller.rpg.xp = xp_for(5);
    for node in [
        Talent::Haggling,
        Talent::Barter,
        Talent::Barter,
        Talent::Barter,
    ] {
        assert!(seller.rpg.talents.edit(
            TalentEdit::Learn(node),
            5,
            seller.appearance.people,
            seller.starter,
        ));
    }
    let purse = buyer.gold + seller.gold;
    let key = u16::from(HeroicIntervention.card().unwrap());
    purchase(&mut buyer, &shop, SunSeal).unwrap();
    purchase(&mut buyer, &shop, HeroicIntervention).unwrap();
    assert!(buyer.withdraw(0, SunSeal, 1));
    assert!(buyer.sell_card(key));
    assert!(seller.grant(SunSeal));
    assert!(seller.grant_card(key));
    let before_sale = seller.gold;
    sell(&mut seller, &shop, 0, SunSeal, 1).unwrap();
    sell_card(&mut seller, &shop, key).unwrap();
    assert_eq!(seller.gold - before_sale, 21 + 6);
    assert!(buyer.gold + seller.gold <= purse);
}

#[test]
fn bought_cards_bypass_bag_capacity_and_reach_their_own_limit() {
    let shop = merchant(&[(Hood, 6), (HeroicIntervention, 37)]);
    let mut c = traveller();
    c.gold = 100;
    give(&mut c, Boots, POUCH_SIZE);
    let full = c.clone();
    assert_eq!(purchase(&mut c, &shop, Hood), Err(Notice::BagFull));
    assert!(!c.grant(HeroicIntervention));
    assert_eq!(c, full);
    let key = u16::from(HeroicIntervention.card().unwrap());
    for _ in 0..98 {
        assert!(c.grant_card(key));
    }
    purchase(&mut c, &shop, HeroicIntervention).unwrap();
    assert_eq!(c.cards[usize::from(key)], 99);
    assert_eq!(c.gold, 63);
    assert_eq!(c.bag, full.bag);
    assert_eq!(c.inventory, full.inventory);
    let capped = c.clone();
    assert_eq!(
        purchase(&mut c, &shop, HeroicIntervention),
        Err(Notice::Owned)
    );
    assert_eq!(c, capped);
    assert!(c.valid());
}

#[test]
fn four_copy_limit_is_distinct_from_ownership_and_inactive_decks_protect_spares() {
    let shop = merchant(&[(HeroicIntervention, 37)]);
    let mut c = traveller();
    let key = u16::from(HeroicIntervention.card().unwrap());
    let i = usize::from(key);
    c.gold = 100;
    assert_eq!(decks::owned(&c)[i], 3);
    purchase(&mut c, &shop, HeroicIntervention).unwrap();
    purchase(&mut c, &shop, HeroicIntervention).unwrap();
    assert_eq!(c.gold, 26);
    assert_eq!(decks::owned(&c)[i], 5);
    assert_eq!(decks::sellable(&c, key), 2);
    assert_eq!(decks::playable(&c)[i], 4);
    assert_eq!(c.starter, 0);
    c.decks[2] = decks::starter(0, false).unwrap().to_vec();
    c.decks[2][i] = 5;
    assert!(!c.valid());
    c.decks[2][i] = 4;
    assert!(c.valid());
    assert_eq!(decks::sellable(&c, key), 1);
    sell_card(&mut c, &shop, key).unwrap();
    assert_eq!(decks::sellable(&c, key), 0);
    assert_eq!(c.gold, 31);
    let protected = c.clone();
    assert_eq!(sell_card(&mut c, &shop, key), Err(Notice::Unavailable));
    assert_eq!(c, protected);
    c.decks[2].clear();
    assert_eq!(decks::sellable(&c, key), 1);
    sell_card(&mut c, &shop, key).unwrap();
    assert_eq!(c.gold, 36);
    assert!(c.cards.is_empty());
    assert_eq!(sell_card(&mut c, &shop, key), Err(Notice::Unavailable));
    assert_eq!(decks::owned(&c)[i], 3);
    assert_eq!(c.gold, 36);
    assert!(c.valid());
}

#[test]
fn barter_preserves_legacy_slots_and_never_uses_a_worn_copy() {
    let mut c = legacy();
    c.inventory = vec![Crown, Band, Boots];
    c.equipped = vec![Crown];
    assert!(c.barter(Crown, Hood).is_none());
    assert!(c.barter(Band, Boots).is_none());
    assert!(c.barter(Band, HeroicIntervention).is_none());
    assert!(c.barter(Hood, Amber).is_none());
    let next = c.barter(Band, Hood).unwrap();
    assert_eq!(next.inventory, [Crown, Hood, Boots]);
    assert!(next.bag.is_empty());
    assert_eq!(next.barter(Hood, Band).unwrap(), c);
    give(&mut c, Crown, 1);
    let spare = c.barter(Crown, Hood).unwrap();
    assert_eq!(spare.equipped, [Crown]);
    assert!(!spare.can_give(Crown));
    assert!(spare.can_give(Hood));
    assert!(spare.valid());
}

#[test]
fn barter_in_a_full_bag_needs_a_vacancy_or_a_matching_partial_stack() {
    let mut c = traveller();
    give(&mut c, Amber, 2);
    give(&mut c, MoonPetal, 1);
    give(&mut c, Boots, POUCH_SIZE - 2);
    assert!(c.barter(Amber, Amber).is_none());
    assert!(c.barter(Amber, Hood).is_none());
    let next = c.barter(Amber, MoonPetal).unwrap();
    assert_eq!(&next.bag[..2], &[stack(Amber, 1), stack(MoonPetal, 2)]);
    assert_eq!(next.barter(MoonPetal, Amber).unwrap(), c);
    let final_trade = next.barter(Amber, Hood).unwrap();
    assert_eq!(final_trade.bag[0], stack(Hood, 1));
    assert!(!final_trade.inventory.contains(&Amber));
    assert!(final_trade.valid());
}
