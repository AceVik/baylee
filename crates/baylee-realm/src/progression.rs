//! Pure, server-owned transitions. A rejected request leaves its input untouched.
use baylee_world_engine::{Loot, World};
use baylee_world_protocol::{
    Appearance, Character, Item, Notice, Npc, NpcRole, Outcome, Point, Quest, Zone, rpg,
};
use uuid::Uuid;

pub(super) mod commerce;
pub(super) mod drops;
mod life;
pub(crate) use life::{consume, encounter_rewards, settle};
pub(super) mod portal;

/// Keep the request bound to the deck that was active in the hero sheet.
pub(super) fn progress(c: &mut Character, slot: u8, change: rpg::Progress) -> Result<(), Notice> {
    if slot != c.starter {
        return Err(Notice::Unavailable);
    }
    if change == rpg::Progress::Rest {
        return life::rest(c);
    }
    change.apply(c).then_some(()).ok_or(Notice::Unavailable)
}

pub(super) fn create(appearance: Appearance, starter: u8, at: Point) -> Result<Character, Notice> {
    let c = Character {
        name: String::new(),
        decks: Default::default(),
        archived_decks: Default::default(),
        met: vec![],
        tale: vec![],
        id: Uuid::now_v7(),
        revision: 1,
        appearance,
        starter,
        zone: Zone::Town,
        at,
        gold: rpg::starting_gold(appearance.people),
        rpg: rpg::Rpg::default(),
        inventory: vec![],
        equipped: vec![],
        completed: vec![],
        active: None,
        won: false,
        earned: false,
        victories: 0,
        cards: vec![],
        // An omitted vector belongs to a legacy character with 32 slots.
        bag: vec![None; baylee_world_protocol::POUCH_SIZE],
        drops: vec![],
        portal: None,
    };
    c.valid().then_some(c).ok_or(Notice::Unavailable)
}

pub(super) fn quest<'w>(world: &'w World, c: &'w Character) -> Option<&'w Quest> {
    world
        .quests()
        .iter()
        .chain(crate::story::available(world, c))
        .find(|q| {
            c.active
                .map_or_else(|| !c.completed.contains(&q.id), |id| q.id == id)
        })
}

pub(super) fn accept(c: &mut Character, q: &Quest) -> Result<(), Notice> {
    if c.active.is_some() || c.completed.contains(&q.id) {
        return Err(Notice::Objective);
    }
    c.active = Some(q.id);
    c.won = false;
    Ok(())
}

pub(super) fn complete(c: &mut Character, q: &Quest) -> Result<(), Notice> {
    if c.active != Some(q.id) || (q.win && !c.won) || c.completed.contains(&q.id) {
        return Err(Notice::Objective);
    }
    c.gold = c
        .gold
        .checked_add(c.quest_gold(q.gold))
        .ok_or(Notice::Unavailable)?;
    let xp = c.boosted_xp(rpg::quest_xp());
    life::advance(c, xp);
    c.earned |= q.card;
    c.completed.push(q.id);
    c.active = None;
    c.won = false;
    Ok(())
}

pub(super) fn purchase(c: &mut Character, npc: &Npc, item: Item) -> Result<(), Notice> {
    if npc.role != NpcRole::Merchant {
        return Err(Notice::Unavailable);
    }
    let offer = npc
        .offers
        .iter()
        .find(|o| o.item == item)
        .ok_or(Notice::Unavailable)?;
    if !item.stackable() && c.inventory.contains(&item) {
        return Err(Notice::Owned);
    }
    let remaining = c
        .gold
        .checked_sub(u32::from(baylee_world_protocol::offer_price(
            c,
            item,
            offer.price,
        )))
        .ok_or(Notice::Poor)?;
    if let Some(index) = item.card() {
        if !c.grant_card(u16::from(index)) {
            return Err(Notice::Owned);
        }
    } else if !c.grant(item) {
        return Err(Notice::BagFull);
    }
    c.gold = remaining;
    Ok(())
}

pub(super) fn equip(c: &mut Character, item: Item, wear: bool) -> Result<(), Notice> {
    if c.set_worn(item, wear, None) {
        Ok(())
    } else if !wear && c.equipped.contains(&item) {
        Err(Notice::BagFull)
    } else {
        Err(Notice::Unavailable)
    }
}

fn reward(
    world: &World,
    c: &mut Character,
    result: Outcome,
    loot: Option<Loot>,
    encounter: Uuid,
) -> Notice {
    match result {
        Outcome::Victory => {
            c.victories = c.victories.saturating_add(1);
            // Before the per-enemy reservation migration every victory paid
            // six gold. It cannot prove a kill against a named target.
            c.gold = c
                .gold
                .saturating_add(c.victory_gold(loot.map_or(6, |row| row.gold)));
            if let Some(row) = loot {
                c.earned |= row.card;
                drops::scatter(world, c, row, encounter);
            }
            if quest(world, c).is_some_and(|q| {
                q.win
                    && c.active == Some(q.id)
                    && q.enemy.map_or(c.zone == Zone::Forest, |enemy| {
                        loot.is_some_and(|row| row.id == enemy)
                    })
            }) {
                c.won = true;
            }
            Notice::Victory
        }
        Outcome::Defeat => Notice::Defeat,
        Outcome::Draw => Notice::Draw,
        Outcome::Aborted | Outcome::Active => Notice::Interrupted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacing_shoulders_is_atomic_and_never_stacks_life() {
        let mut hero = create(Appearance::default(), 0, Point::default()).unwrap();
        for item in [Item::Mantle, Item::Pauldrons, Item::Hood] {
            assert!(hero.grant(item));
        }
        equip(&mut hero, Item::Mantle, true).unwrap();
        equip(&mut hero, Item::Hood, true).unwrap();
        equip(&mut hero, Item::Pauldrons, true).unwrap();
        equip(&mut hero, Item::Pauldrons, true).unwrap();
        assert_eq!(hero.equipped, [Item::Hood, Item::Pauldrons]);
        assert_eq!(baylee_world_protocol::bonus_life(&hero), 3);
        assert!(hero.valid());
        assert_eq!(
            equip(&mut hero, Item::Crown, true),
            Err(Notice::Unavailable)
        );
        hero.equipped.push(Item::Mantle);
        assert!(!hero.valid());
    }
    #[test]
    fn rewards_require_a_confirmed_victory_during_the_quest() {
        let w = World::builtin().unwrap();
        let mut c = create(Appearance::default(), 0, Point::default()).unwrap();
        let first = &quest(&w, &c).unwrap().clone();
        assert_eq!(complete(&mut c, first), Err(Notice::Objective));
        accept(&mut c, first).unwrap();
        complete(&mut c, first).unwrap();
        let paid = c.clone();
        assert_eq!(complete(&mut c, first), Err(Notice::Objective));
        assert_eq!(c, paid);
        let hunt = &quest(&w, &c).unwrap().clone();
        assert!(hunt.win);
        let scout = w.loot(7);
        c.zone = Zone::Forest;
        reward(&w, &mut c, Outcome::Victory, scout, Uuid::now_v7());
        accept(&mut c, hunt).unwrap();
        let before = c.clone();
        for outcome in [
            Outcome::Aborted,
            Outcome::Defeat,
            Outcome::Draw,
            Outcome::Active,
        ] {
            reward(&w, &mut c, outcome, w.loot(9), Uuid::now_v7());
            assert_eq!(complete(&mut c, hunt), Err(Notice::Objective));
            assert_eq!(c, before);
        }
        reward(&w, &mut c, Outcome::Victory, scout, Uuid::now_v7());
        complete(&mut c, hunt).unwrap();
        assert!(c.earned && !c.won && c.active.is_none());
        assert_eq!(c.gold, before.gold + 6 + u32::from(hunt.gold));
    }

    #[test]
    fn only_a_confirmed_kill_of_the_target_counts_and_gear_never_stacks() {
        let w = World::builtin().unwrap();
        let boss = w.loot(24).unwrap();
        let hunt = w
            .quests()
            .iter()
            .find(|q| q.enemy == Some(boss.id))
            .unwrap();
        let mut c = create(Appearance::default(), 2, Point::default()).unwrap();
        c.zone = Zone::Dungeon;
        accept(&mut c, hunt).unwrap();
        reward(&w, &mut c, Outcome::Victory, w.loot(23), Uuid::now_v7());
        assert!(!c.won && !c.earned);
        assert_eq!(complete(&mut c, hunt), Err(Notice::Objective));
        let before = c.clone();
        for outcome in [
            Outcome::Aborted,
            Outcome::Defeat,
            Outcome::Draw,
            Outcome::Active,
        ] {
            reward(&w, &mut c, outcome, Some(boss), Uuid::now_v7());
            assert_eq!(c, before);
        }
        reward(&w, &mut c, Outcome::Victory, Some(boss), Uuid::now_v7());
        assert!(c.won && c.earned && c.valid());
        assert_eq!(c.gold, before.gold + u32::from(boss.gold));
        assert!(c.inventory.is_empty());
        assert_eq!(c.equipped, before.equipped);
        reward(&w, &mut c, Outcome::Victory, Some(boss), Uuid::now_v7());
        for item in [Item::Pauldrons, Item::Crown] {
            assert_eq!(
                c.drops
                    .iter()
                    .filter(|d| d.prize == baylee_world_protocol::Prize::Gear(item))
                    .count(),
                1
            );
        }
        assert_eq!(c.victories, before.victories + 2);
        complete(&mut c, hunt).unwrap();
    }

    #[test]
    fn a_dungeon_kill_does_not_finish_a_forest_hunt() {
        let w = World::builtin().unwrap();
        let mut c = create(Appearance::default(), 0, Point::default()).unwrap();
        c.zone = Zone::Dungeon;
        let quest = w
            .quests()
            .iter()
            .find(|q| q.win && q.enemy.is_none())
            .unwrap();
        accept(&mut c, quest).unwrap();
        reward(&w, &mut c, Outcome::Victory, w.loot(21), Uuid::now_v7());
        assert!(!c.won);
        c.zone = Zone::Forest;
        let before = c.gold;
        reward(&w, &mut c, Outcome::Victory, None, Uuid::now_v7());
        assert_eq!(c.gold, before + 6);
        assert!(c.won);
    }

    #[test]
    fn shop_charges_once_and_slots_are_owned() {
        let w = World::builtin().unwrap();
        let (_, merchant) = w.npc(3).unwrap();
        let mut c = create(Appearance::default(), 1, Point::default()).unwrap();
        assert!(equip(&mut c, Item::Band, true).is_err());
        purchase(&mut c, merchant, Item::Band).unwrap();
        let paid = c.clone();
        assert_eq!(purchase(&mut c, merchant, Item::Band), Err(Notice::Owned));
        assert_eq!(purchase(&mut c, merchant, Item::Boots), Err(Notice::Poor));
        assert_eq!(c, paid);
        equip(&mut c, Item::Band, true).unwrap();
        equip(&mut c, Item::Band, true).unwrap();
        assert_eq!(c.equipped, vec![Item::Band]);
        equip(&mut c, Item::Band, false).unwrap();
        assert!(c.equipped.is_empty());
    }
}
